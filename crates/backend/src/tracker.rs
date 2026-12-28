//! Keeps Bode's view of the contest in sync with DOMjudge.

use crate::first_solve::{FirstSolve, excluded_teams, first_solves};
use crate::{domjudge::Client, store::Store};
use anyhow::Context;
use bode_core::{
    balloon::{Balloon, Ticket, from_domjudge},
    domjudge::{Group, Team},
    print_job::PrintJob,
    settings::GroupFilters,
    snapshot::{DomjudgeStatus, Snapshot},
};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::{Notify, watch};
use tokio_stream::wrappers::WatchStream;

/// How often to refresh without a trigger. Only a safety net: the triggers
/// (event feed, deliveries, saving the connection or group filters, a new
/// contest) are the fast path.
const REFRESH_INTERVAL: Duration = Duration::from_secs(5);

/// The pause after every refresh, so a burst of events costs one refresh per
/// pause instead of back-to-back ones.
const REFRESH_PAUSE: Duration = Duration::from_millis(500);

/// Refreshes on a timer and on request, and publishes the result to every
/// subscriber.
pub struct Tracker {
    store: Store,
    sender: watch::Sender<Snapshot>,
    refresh_requested: Notify,
    /// Held during a refresh, so "new contest" can't clear the store in the
    /// middle of one and have it record a first solve of the old contest.
    refreshing: tokio::sync::Mutex<()>,
    /// Balloons whose ticket is queued or printing.
    printing: Mutex<HashSet<u32>>,
    /// Balloons held back for their problem's first solve since Bode started:
    /// they print automatically when released, however late.
    held: Mutex<HashSet<u32>>,
}

impl Tracker {
    pub fn new(store: Store) -> Self {
        Tracker {
            store,
            sender: watch::Sender::new(Snapshot::default()),
            refresh_requested: Notify::new(),
            refreshing: tokio::sync::Mutex::default(),
            printing: Mutex::default(),
            held: Mutex::default(),
        }
    }

    /// Balloons that were held back at some point since Bode started.
    // shortcut: an automatically detected reset doesn't clear it, so a reused held id may print although old; clear it if that ever matters.
    pub fn held(&self) -> HashSet<u32> {
        self.held.lock().unwrap().clone()
    }

    /// The latest published snapshot.
    pub fn snapshot(&self) -> Snapshot {
        self.sender.borrow().clone()
    }

    /// The current snapshot, then every change. A slow reader skips straight
    /// to the latest one.
    pub fn updates(&self) -> WatchStream<Snapshot> {
        WatchStream::new(self.sender.subscribe())
    }

    /// Asks for a refresh. Calls made during a refresh collapse into one.
    pub fn trigger_refresh(&self) {
        self.refresh_requested.notify_one();
    }

    /// Refreshes right away, then on every trigger or tick. Subscribers only
    /// wake when the snapshot actually changes. Never returns: spawn it.
    pub async fn run(&self) -> ! {
        let mut interval = tokio::time::interval(REFRESH_INTERVAL);
        // Ticks missed during a slow refresh must not pile up into a burst afterwards.
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                _ = self.refresh_requested.notified() => {}
            };
            let refreshing = self.refreshing.lock().await;
            let (mut new, held) = refresh(&self.store).await;
            self.held.lock().unwrap().extend(held);
            new.apply_tickets(&self.tickets().await);
            new.print_jobs = match self.print_jobs().await {
                Ok(jobs) => jobs,
                Err(e) => {
                    eprintln!("reading print jobs: {e:#}");
                    self.sender.borrow().print_jobs.clone()
                }
            };
            self.sender.send_if_modified(|current| current.merge(new));
            drop(refreshing);
            tokio::time::sleep(REFRESH_PAUSE).await;
        }
    }

    /// Forgets print jobs, first solves, held balloons and tickets without a
    /// submit time (see [`Store::clear_contest`]), for a new contest.
    pub async fn start_new_contest(&self) -> anyhow::Result<()> {
        let _refreshing = self.refreshing.lock().await;
        self.store.clear_contest().await?;
        self.held.lock().unwrap().clear();
        self.publish_print_jobs().await;
        self.trigger_refresh();
        Ok(())
    }

    /// Marks the balloon delivered (or undoes that) in DOMjudge, then triggers
    /// a refresh so every subscriber sees it.
    pub async fn set_delivered(&self, balloon_id: u32, delivered: bool) -> anyhow::Result<()> {
        let client = client(&self.store)
            .await?
            .context("DOMjudge connection not configured")?;
        let what = if delivered {
            "delivered"
        } else {
            "undelivered"
        };
        client
            .set_balloon_delivered(balloon_id, delivered)
            .await
            .with_context(|| format!("marking balloon {balloon_id} {what}"))?;
        self.trigger_refresh();
        Ok(())
    }

    /// Marks the ticket as printing. `false` if it already was, or if the
    /// balloon isn't in the list: a failed print of it would record it as seen.
    pub fn start_printing(&self, balloon_id: u32) -> bool {
        if !self
            .sender
            .borrow()
            .balloons
            .iter()
            .any(|b| b.id == balloon_id)
        {
            return false;
        }
        if !self.printing.lock().unwrap().insert(balloon_id) {
            return false;
        }
        let tickets = HashMap::from([(balloon_id, Ticket::Printing)]);
        self.sender
            .send_if_modified(|current| current.apply_tickets(&tickets));
        true
    }

    /// Publishes the stored outcome of a print.
    pub async fn finish_printing(&self, balloon_id: u32) {
        self.printing.lock().unwrap().remove(&balloon_id);
        let tickets = self.tickets().await;
        self.sender
            .send_if_modified(|current| current.apply_tickets(&tickets));
    }

    /// Publishes the stored print jobs now, without waiting for a refresh.
    pub async fn publish_print_jobs(&self) {
        match self.print_jobs().await {
            Ok(jobs) => {
                self.sender.send_if_modified(|current| {
                    let changed = current.print_jobs != jobs;
                    current.print_jobs = jobs;
                    changed
                });
            }
            Err(e) => eprintln!("reading print jobs: {e:#}"),
        }
    }

    /// The stored print jobs, or `None` while they are turned off.
    async fn print_jobs(&self) -> anyhow::Result<Option<Vec<PrintJob>>> {
        if !self.store.print_jobs_enabled().await? {
            return Ok(None);
        }
        Ok(Some(self.store.print_jobs().await?))
    }

    /// Stored ticket states, with printing ones on top. On a database error
    /// every ticket shows as not printed rather than stopping the refresh.
    async fn tickets(&self) -> HashMap<u32, Ticket> {
        // A print may start or finish during the read: overlay the ids from
        // before and after it, or its restart marker shows as a failure.
        let before = self.printing.lock().unwrap().clone();
        let mut tickets = self.store.tickets().await.unwrap_or_else(|e| {
            eprintln!("reading tickets: {e}");
            HashMap::new()
        });
        for &id in before.iter().chain(self.printing.lock().unwrap().iter()) {
            tickets.insert(id, Ticket::Printing);
        }
        tickets
    }
}

/// Fetches everything once, with the ids of the balloons held back for their
/// problem's first solve. Never fails: every outcome is a snapshot, and on an
/// error it has no balloons ([`Snapshot::merge`] keeps the last ones).
pub async fn refresh(store: &Store) -> (Snapshot, Vec<u32>) {
    let status = match fetch(store).await {
        Ok(Some(fetched)) => return fetched,
        Ok(None) => DomjudgeStatus::Unconfigured,
        Err(e) => DomjudgeStatus::Error(format!("{e:#}")),
    };
    (
        Snapshot {
            status,
            ..Default::default()
        },
        Vec::new(),
    )
}

/// The contest's groups, for picking filters. `None` without a connection.
pub async fn groups(store: &Store) -> anyhow::Result<Option<Vec<Group>>> {
    let Some(client) = client(store).await? else {
        return Ok(None);
    };
    let groups = client.fetch_groups().await.context("fetching groups")?;
    Ok(Some(groups))
}

/// A client for the stored connection, `None` if there is none.
pub(crate) async fn client(store: &Store) -> anyhow::Result<Option<Client>> {
    let Some(config) = store
        .domjudge_config()
        .await
        .context("reading DOMjudge connection")?
    else {
        return Ok(None);
    };
    Ok(Some(Client::new(config)))
}

/// Flags each problem's first solve, and takes out the undelivered balloons
/// of problems whose first solve isn't certain yet. Returns their ids and
/// problem labels.
async fn settle_first_solves(
    client: &Client,
    store: &Store,
    teams: &[Team],
    filters: &GroupFilters,
    balloons: &mut Vec<Balloon>,
) -> anyhow::Result<Vec<(u32, String)>> {
    let mut settled = store.first_solves().await.context("reading first solves")?;
    let mut held = Vec::new();
    let excluded = excluded_teams(teams, filters);
    // Only a balloon of a team that can be the first solve needs the submissions: others are never held or flagged.
    if balloons
        .iter()
        .any(|b| !settled.contains_key(&b.problem_id) && !excluded.contains(b.team_id.as_str()))
    {
        let submissions = client
            .fetch_submissions()
            .await
            .context("fetching submissions")?;
        let judgements = client
            .fetch_judgements()
            .await
            .context("fetching judgements")?;
        let standings =
            first_solves(&submissions, &judgements, &excluded).context("finding first solves")?;
        let mut waiting = HashSet::new();
        let mut found = Vec::new();
        for (problem, standing) in standings {
            // A settled first solve never moves, not even after a rejudge.
            if settled.contains_key(&problem) {
                continue;
            }
            match standing {
                FirstSolve::Team(team) => {
                    found.push((problem.clone(), team.clone()));
                    settled.insert(problem, team);
                }
                FirstSolve::Waiting => {
                    waiting.insert(problem);
                }
            }
        }
        if !found.is_empty() {
            store
                .record_first_solves(&found, filters, client.config())
                .await
                .context("recording first solves")?;
        }
        // A delivered balloon is never held, nor one of a team that can't be
        // the first solve.
        balloons.retain(|b| {
            let hold = !b.done
                && waiting.contains(&b.problem_id)
                && !excluded.contains(b.team_id.as_str());
            if hold {
                held.push((b.id, b.problem_label.clone()));
            }
            !hold
        });
    }
    for b in balloons.iter_mut() {
        b.first_solve = settled.get(&b.problem_id) == Some(&b.team_id);
    }
    Ok(held)
}

async fn fetch(store: &Store) -> anyhow::Result<Option<(Snapshot, Vec<u32>)>> {
    let Some(client) = client(store).await? else {
        return Ok(None);
    };
    let balloons_from_dj = client.fetch_balloons().await.context("fetching balloons")?;
    let teams = client.fetch_teams().await.context("fetching teams")?;
    let filters = store
        .group_filters()
        .await
        .context("reading group filters")?;
    let submit_times: HashMap<u32, f64> = balloons_from_dj
        .iter()
        .filter_map(|b| Some((b.balloon_id, b.time.parse().ok()?)))
        .collect();
    store
        .forget_other_contest(&submit_times)
        .await
        .context("forgetting another contest's tickets")?;
    let all_ids: Vec<u32> = balloons_from_dj.iter().map(|b| b.balloon_id).collect();
    let mut balloons = from_domjudge(balloons_from_dj, &teams, &filters);
    // Hidden balloons count as seen, so automatic printing skips them after
    // their group is shown again.
    let shown: HashSet<u32> = balloons.iter().map(|b| b.id).collect();
    let hidden: Vec<(u32, Option<f64>)> = all_ids
        .into_iter()
        .filter(|id| !shown.contains(id))
        .map(|id| (id, submit_times.get(&id).copied()))
        .collect();
    if !hidden.is_empty() {
        store
            .mark_seen(&hidden)
            .await
            .context("recording hidden balloons")?;
    }
    let held = settle_first_solves(&client, store, &teams, &filters, &mut balloons).await?;
    let held_ids = held.iter().map(|(id, _)| *id).collect();
    let mut held_problems: Vec<String> = held.into_iter().map(|(_, label)| label).collect();
    held_problems.sort();
    held_problems.dedup();
    let frozen = client
        .fetch_contest_state()
        .await
        .context("fetching contest state")?
        .is_frozen();
    let snapshot = Snapshot {
        balloons,
        held_problems,
        frozen,
        status: DomjudgeStatus::Ok,
        ..Default::default()
    };
    Ok(Some((snapshot, held_ids)))
}
