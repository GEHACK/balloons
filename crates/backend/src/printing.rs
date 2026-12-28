//! The print queue: one ticket at a time, with retries, and automatic
//! printing of new balloons.

use crate::clock::now;
use crate::maps::Maps;
use crate::printer::print_png;
use crate::store::Store;
use crate::ticket::{DEFAULT_TEMPLATE, Renderer, TicketData};
use crate::tracker::Tracker;
use anyhow::Context;
use bode_core::balloon::Balloon;
use bode_core::map::MapSettings;
use bode_core::settings::TicketTemplate;
use bode_core::snapshot::DomjudgeStatus;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_stream::StreamExt;

/// Waits before each retry: three retries after the first attempt.
const RETRY_DELAYS: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
];

/// How old a submission may be, in seconds, for its balloon to print
/// automatically. Older ones wait for Print on their card.
const AUTO_PRINT_WINDOW: f64 = 5.0 * 60.0;

/// Stored while a ticket waits or prints, so one that a restart cuts off shows as failed.
const INTERRUPTED: &str = "Bode restarted before this ticket was recorded as printed. Check the printer before reprinting.";

/// The current time in unix seconds.
fn unix_now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

pub struct Printing {
    store: Store,
    tracker: Arc<Tracker>,
    renderer: Arc<Renderer>,
    maps: Maps,
    queue: mpsc::UnboundedSender<u32>,
    /// The printer takes one connection at a time: queued tickets and test
    /// prints wait for their turn.
    printer: tokio::sync::Mutex<()>,
}

impl Printing {
    /// The queue's receiving end goes to [`Printing::run`].
    pub fn new(store: Store, tracker: Arc<Tracker>) -> (Self, mpsc::UnboundedReceiver<u32>) {
        let (queue, receiver) = mpsc::unbounded_channel();
        let printing = Printing {
            store,
            tracker,
            renderer: Arc::new(Renderer::new()),
            maps: Maps::new(),
            queue,
            printer: tokio::sync::Mutex::new(()),
        };
        (printing, receiver)
    }

    /// Queues a ticket, unless the balloon is already queued or printing.
    pub async fn print(&self, balloon_id: u32) {
        // In this order: the snapshot shows Printing over the marker, and the
        // outcome is always recorded after it.
        if !self.tracker.start_printing(balloon_id) {
            return;
        }
        if let Err(e) = self.store.record_failed(balloon_id, INTERRUPTED).await {
            eprintln!("recording the queued ticket of balloon {balloon_id}: {e}");
        }
        // The receiver lives as long as `run`, which never returns.
        let _ = self.queue.send(balloon_id);
    }

    /// Prints queued tickets and new balloons. Never returns: spawn it.
    pub async fn run(self: Arc<Self>, mut receiver: mpsc::UnboundedReceiver<u32>) -> ! {
        tokio::spawn(self.clone().print_new_balloons());
        loop {
            let balloon_id = receiver.recv().await.expect("the sender lives in self");
            // Read before printing: the list may hold another contest by then.
            let submitted_at = self
                .tracker
                .snapshot()
                .balloons
                .iter()
                .find(|b| b.id == balloon_id)
                .and_then(|b| b.submitted_at);
            let result = self.print_with_retries(balloon_id).await;
            // Before the outcome, so a recorded ticket always has its time.
            if let Err(e) = self.store.mark_seen(&[(balloon_id, submitted_at)]).await {
                eprintln!("recording the submit time of balloon {balloon_id}: {e}");
            }
            let recorded = match result {
                Ok(()) => {
                    self.store
                        .record_printed(balloon_id, &now("%Y-%m-%d %H:%M:%S"))
                        .await
                }
                Err(e) => {
                    self.store
                        .record_failed(balloon_id, &format!("{e:#}"))
                        .await
                }
            };
            if let Err(e) = recorded {
                eprintln!("recording the ticket of balloon {balloon_id}: {e}");
            }
            self.tracker.finish_printing(balloon_id).await;
        }
    }

    async fn print_with_retries(&self, balloon_id: u32) -> anyhow::Result<()> {
        let snapshot = self.tracker.snapshot();
        let balloon = snapshot
            .balloons
            .iter()
            .find(|b| b.id == balloon_id)
            .with_context(|| format!("balloon {balloon_id} is not in the list"))?;
        let settings = self
            .store
            .printer_settings()
            .await
            .context("reading the printer settings")?;
        // A missing or malformed address won't get better with a retry.
        settings.host_port().map_err(anyhow::Error::msg)?;
        let mut ticket = TicketData::new(balloon, &snapshot.balloons, now("%d-%m-%Y %H:%M"));
        ticket.map = self.map(balloon).await;
        let template = self
            .store
            .ticket_template()
            .await
            .context("reading the ticket template")?;
        let png = {
            let (renderer, settings) = (self.renderer.clone(), settings.clone());
            tokio::task::spawn_blocking(move || {
                renderer.render(&ticket, settings.width_dots, template.as_deref())
            })
            .await??
        };
        let png = Arc::new(png);
        let mut result = self.send(&settings, &png).await;
        for delay in RETRY_DELAYS {
            if result.is_ok() {
                break;
            }
            tokio::time::sleep(delay).await;
            result = self.send(&settings, &png).await;
        }
        result
    }

    /// The team's map, or `None` with maps off, without a map URL or when it
    /// can't be fetched: a ticket without a map beats no ticket.
    async fn map(&self, balloon: &Balloon) -> Option<Vec<u8>> {
        let template = match self.store.map_settings().await {
            Ok(MapSettings {
                enabled: true,
                url: template,
            }) => template,
            Ok(_) => return None,
            Err(e) => {
                eprintln!("reading the map setting: {e}");
                return None;
            }
        };
        let url = template.for_team(&balloon.team_id, balloon.location.as_deref())?;
        match self.maps.fetch(&url).await {
            Ok(map) => Some(map),
            Err(e) => {
                eprintln!(
                    "ticket of balloon {}: printing without its map: {e:#}",
                    balloon.id
                );
                None
            }
        }
    }

    /// The ticket template in use: the built-in one until a custom one is saved.
    pub async fn template(&self) -> anyhow::Result<TicketTemplate> {
        let current = self.store.ticket_template().await?;
        Ok(TicketTemplate {
            current: current.unwrap_or_else(|| DEFAULT_TEMPLATE.to_string()),
            default: DEFAULT_TEMPLATE.to_string(),
        })
    }

    /// Refuses a template that is empty or doesn't compile. The built-in text
    /// is stored as no custom template, so a newer Bode's template applies.
    pub async fn save_template(&self, template: String) -> anyhow::Result<()> {
        anyhow::ensure!(
            !template.trim().is_empty(),
            "The template is empty. Use Restore default to start over."
        );
        self.check_template(template.clone()).await?;
        self.store
            .set_ticket_template((template != DEFAULT_TEMPLATE).then_some(template.as_str()))
            .await?;
        Ok(())
    }

    /// The sample ticket rendered with `template` at the printer's paper
    /// width; an error if it doesn't compile.
    pub async fn check_template(&self, template: String) -> anyhow::Result<Vec<u8>> {
        let width = self
            .store
            .printer_settings()
            .await
            .context("reading the printer settings")?
            .width_dots;
        let renderer = self.renderer.clone();
        tokio::task::spawn_blocking(move || renderer.check(&template, width)).await?
    }

    /// Prints the sample ticket with `template` once, straight away rather
    /// than through the queue, as soon as the printer is free.
    pub async fn test_print(&self, template: String) -> anyhow::Result<()> {
        let png = self.check_template(template).await?;
        let settings = self
            .store
            .printer_settings()
            .await
            .context("reading the printer settings")?;
        self.send(&settings, &Arc::new(png)).await
    }

    async fn send(
        &self,
        settings: &bode_core::settings::PrinterSettings,
        png: &Arc<Vec<u8>>,
    ) -> anyhow::Result<()> {
        let (settings, png) = (settings.clone(), png.clone());
        let _turn = self.printer.lock().await;
        tokio::task::spawn_blocking(move || print_png(&settings, &png)).await?
    }

    /// With automatic printing on, queues the balloons [`to_print`] picks: a
    /// balloon that shows up late (a DOMjudge setting changed, another contest)
    /// is a new balloon for Bode, but not a new solve.
    async fn print_new_balloons(self: Arc<Self>) {
        let mut updates = self.tracker.updates();
        while let Some(snapshot) = updates.next().await {
            if snapshot.status != DomjudgeStatus::Ok {
                continue;
            }
            match self.store.printer_settings().await {
                Ok(settings) if settings.auto_print => {}
                Ok(_) => continue,
                Err(e) => {
                    eprintln!("reading the printer settings: {e}");
                    continue;
                }
            }
            let seen: Vec<_> = snapshot
                .balloons
                .iter()
                .map(|b| (b.id, b.submitted_at))
                .collect();
            let new = match self.store.mark_seen(&seen).await {
                Ok(new) => new,
                Err(e) => {
                    eprintln!("recording seen balloons: {e}");
                    continue;
                }
            };
            for id in to_print(&snapshot.balloons, &new, unix_now(), &self.tracker.held()) {
                self.print(id).await;
            }
        }
    }
}

/// The balloons to print automatically: the undelivered `new` ones (not seen
/// before) that were submitted within `AUTO_PRINT_WINDOW` of `now`, or were
/// `held` for their problem's first solve, or are that first solve, however
/// long ago: judging that takes long is how a hold comes about, and the first
/// solve is the one whose judging held the rest; there is at most one first
/// solve per problem.
/// A delivered balloon never needs a ticket, e.g. one handed out while Bode
/// was down.
pub fn to_print(balloons: &[Balloon], new: &[u32], now: f64, held: &HashSet<u32>) -> Vec<u32> {
    balloons
        .iter()
        .filter(|b| {
            !b.done
                && new.contains(&b.id)
                && (held.contains(&b.id)
                    || b.first_solve
                    || b.submitted_within(now, AUTO_PRINT_WINDOW))
        })
        .map(|b| b.id)
        .collect()
}
