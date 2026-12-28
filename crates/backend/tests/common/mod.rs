// Every test crate compiles this module alone and uses only part of it.
#![allow(dead_code)]

use bode_backend::{domjudge::Config, store::Store, tracker::Tracker};
use serde_json::json;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tempfile::{TempDir, tempdir};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::{sleep, timeout},
};

/// A store on an empty database in a temporary directory. Keep the `TempDir`
/// alive for the whole test: dropping it deletes the database.
pub async fn fresh_store() -> (Store, TempDir) {
    let tempdir = tempdir().expect("Making tempdir failed");
    let store = Store::open(tempdir.path().join("db.db"))
        .await
        .expect("Opening db failed");
    (store, tempdir)
}

/// Polls until `check` is true. Panics with `what` after 20 seconds.
pub async fn wait_for(what: &str, mut check: impl AsyncFnMut() -> bool) {
    let waiting = async {
        while !check().await {
            sleep(Duration::from_millis(50)).await;
        }
    };
    timeout(Duration::from_secs(20), waiting)
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for {what}"));
}

/// Lets several refreshes go by.
pub async fn refresh_a_few_times(tracker: &Tracker) {
    for _ in 0..3 {
        tracker.trigger_refresh();
        sleep(Duration::from_millis(600)).await;
    }
}

/// Connection settings for a DOMjudge at `base_url` (contest `demo`).
pub fn config(base_url: &str) -> Config {
    Config {
        base_url: base_url.to_string(),
        user: "balloon".to_string(),
        password: "secret".to_string(),
        contest_id: "demo".to_string(),
    }
}

/// A balloon of a [`FakeDomjudge`]: problem `p` (label `A`), submitted long ago,
/// no location, not delivered. Change that with the methods.
#[derive(Clone)]
pub struct FakeBalloon {
    pub id: u32,
    pub team: String,
    pub problem_id: String,
    pub label: String,
    /// Decimal unix seconds, as DOMjudge sends it.
    pub time: String,
    pub location: Option<String>,
    pub done: bool,
}

impl FakeBalloon {
    pub fn new(id: u32, team: &str) -> Self {
        FakeBalloon {
            id,
            team: team.to_string(),
            problem_id: "p".to_string(),
            label: "A".to_string(),
            time: "1000.5".to_string(),
            location: None,
            done: false,
        }
    }

    pub fn problem(mut self, id: &str, label: &str) -> Self {
        self.problem_id = id.to_string();
        self.label = label.to_string();
        self
    }

    /// Submitted `seconds` ago.
    pub fn age(mut self, seconds: u64) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        self.time = format!("{}.5", now.as_secs() - seconds);
        self
    }

    pub fn location(mut self, location: &str) -> Self {
        self.location = Some(location.to_string());
        self
    }

    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    fn json(&self) -> serde_json::Value {
        json!({
            "balloonid": self.id,
            "time": self.time,
            "contestproblem": {"id": self.problem_id, "label": self.label, "rgb": "#ff0000"},
            "team": format!("{}: Team", self.team),
            "teamid": self.team,
            "location": self.location,
            "done": self.done,
        })
    }
}

struct Contest {
    balloons: Vec<FakeBalloon>,
    /// Team id and its group ids.
    teams: Vec<(String, Vec<String>)>,
    /// Group id, name, hidden.
    groups: Vec<(String, String, bool)>,
    /// Frozen and thawed time.
    state: (Option<String>, Option<String>),
    /// Raw JSON, so a test can also serve unreadable text.
    submissions: String,
    judgements: String,
    /// The answer to every path the fake doesn't know.
    default_body: String,
    /// Method and full path of every request, in order.
    requests: Vec<(String, String)>,
}

impl Contest {
    /// Records the request and answers it: status line and JSON body.
    fn answer(&mut self, method: &str, path: &str) -> (&'static str, String) {
        self.requests.push((method.to_string(), path.to_string()));
        let segments: Vec<&str> = path.split('/').collect();
        match (method, segments.as_slice()) {
            ("POST", [.., "balloons", id, action @ ("done" | "undone")]) => {
                let balloon = self.balloons.iter_mut().find(|b| b.id.to_string() == *id);
                match balloon {
                    Some(balloon) => {
                        balloon.done = *action == "done";
                        ("200 OK", "{}".to_string())
                    }
                    None => ("404 Not Found", "{}".to_string()),
                }
            }
            // The last segment, query included: `event-feed?types=…` is unknown.
            _ => ("200 OK", self.get(segments.last().copied().unwrap_or(""))),
        }
    }

    fn get(&self, resource: &str) -> String {
        let value = match resource {
            "balloons" => json!(
                self.balloons
                    .iter()
                    .map(FakeBalloon::json)
                    .collect::<Vec<_>>()
            ),
            "teams" => json!(
                self.teams
                    .iter()
                    .map(|(id, groups)| json!({"id": id, "group_ids": groups}))
                    .collect::<Vec<_>>()
            ),
            "groups" => json!(
                self.groups
                    .iter()
                    .map(|(id, name, hidden)| json!({"id": id, "name": name, "hidden": hidden}))
                    .collect::<Vec<_>>()
            ),
            "state" => json!({"frozen": self.state.0, "thawed": self.state.1}),
            "submissions" => return self.submissions.clone(),
            "judgements" => return self.judgements.clone(),
            _ => return self.default_body.clone(),
        };
        value.to_string()
    }
}

/// A fake DOMjudge on `127.0.0.1:0`, answering `/balloons`, `/teams`,
/// `/groups`, `/state`, `/submissions` and `/judgements` from a contest the test
/// describes, and `POST balloons/{id}/done` and `/undone` by flipping that
/// balloon's done flag (404 for an unknown balloon). A fresh fake has no
/// balloons, teams or groups, an unfrozen contest and no submissions or
/// judgements. Every method takes `&self`, so a test can change the contest
/// while Bode runs; the next request sees it. Chain the setters:
///
/// ```ignore
/// let fake = FakeDomjudge::start().await;
/// fake.balloon(FakeBalloon::new(1, "t1").age(0))
///     .team("t1", &["part"])
///     .judgements(r#"[{"submission_id":"s1","judgement_type_id":"AC"}]"#);
/// store.set_domjudge_config(&config(fake.url())).await.unwrap();
/// ```
///
/// Any other path gets the *default body*, `{}` unless set with
/// [`default_body`](Self::default_body). Mind the choice: the client parses a
/// list endpoint from `[]` but fails on `{}`, and the reverse for an object.
/// Every path the client fetches has its own arm, so the default only answers
/// what a test doesn't care about (the event feed).
#[derive(Clone)]
pub struct FakeDomjudge {
    url: String,
    contest: Arc<Mutex<Contest>>,
}

impl FakeDomjudge {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let contest = Arc::new(Mutex::new(Contest {
            balloons: Vec::new(),
            teams: Vec::new(),
            groups: Vec::new(),
            state: (None, None),
            submissions: "[]".to_string(),
            judgements: "[]".to_string(),
            default_body: "{}".to_string(),
            requests: Vec::new(),
        }));
        let served = contest.clone();
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let contest = served.clone();
                tokio::spawn(async move {
                    let mut request = [0; 4096];
                    let n = socket.read(&mut request).await.unwrap_or(0);
                    let head = String::from_utf8_lossy(&request[..n]);
                    let mut words = head.split_whitespace();
                    let method = words.next().unwrap_or("");
                    let path = words.next().unwrap_or("");
                    let (status, body) = contest.lock().unwrap().answer(method, path);
                    let response = format!(
                        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = socket.write_all(response.as_bytes()).await;
                });
            }
        });
        FakeDomjudge { url, contest }
    }

    /// Base URL for [`config`].
    pub fn url(&self) -> &str {
        &self.url
    }

    fn contest(&self) -> std::sync::MutexGuard<'_, Contest> {
        self.contest.lock().unwrap()
    }

    /// Adds a balloon; one with the same id is replaced.
    pub fn balloon(&self, balloon: FakeBalloon) -> &Self {
        let mut contest = self.contest();
        contest.balloons.retain(|b| b.id != balloon.id);
        contest.balloons.push(balloon);
        self
    }

    /// Whether balloon `id` is marked delivered, `None` if there is no such balloon.
    pub fn is_done(&self, id: u32) -> Option<bool> {
        let contest = self.contest();
        contest.balloons.iter().find(|b| b.id == id).map(|b| b.done)
    }

    /// Adds a team in `groups`; one with the same id is replaced.
    pub fn team(&self, id: &str, groups: &[&str]) -> &Self {
        let mut contest = self.contest();
        contest.teams.retain(|(team, _)| team != id);
        let groups = groups.iter().map(|g| g.to_string()).collect();
        contest.teams.push((id.to_string(), groups));
        self
    }

    /// Adds a group; one with the same id is replaced.
    pub fn group(&self, id: &str, name: &str, hidden: bool) -> &Self {
        let mut contest = self.contest();
        contest.groups.retain(|(group, ..)| group != id);
        contest
            .groups
            .push((id.to_string(), name.to_string(), hidden));
        self
    }

    /// The contest's frozen and thawed time, `None` for `null`.
    pub fn state(&self, frozen: Option<&str>, thawed: Option<&str>) -> &Self {
        self.contest().state = (frozen.map(str::to_string), thawed.map(str::to_string));
        self
    }

    /// The `/submissions` body, as raw JSON.
    pub fn submissions(&self, json: &str) -> &Self {
        self.contest().submissions = json.to_string();
        self
    }

    /// The `/judgements` body, as raw JSON.
    pub fn judgements(&self, json: &str) -> &Self {
        self.contest().judgements = json.to_string();
        self
    }

    /// The answer to every path the fake has no arm for.
    pub fn default_body(&self, json: &str) -> &Self {
        self.contest().default_body = json.to_string();
        self
    }

    /// Method and full path (query included) of every request so far.
    pub fn requests(&self) -> Vec<(String, String)> {
        self.contest().requests.clone()
    }
}

/// A fake ESC/POS printer on `127.0.0.1:0`: records the bytes of every
/// connection it gets, once the client closes it.
pub struct FakePrinter {
    /// `host:port`, for the printer address setting.
    pub address: String,
    received: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl FakePrinter {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let received = Arc::new(Mutex::new(Vec::new()));
        let sink = received.clone();
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let sink = sink.clone();
                tokio::spawn(async move {
                    let mut bytes = Vec::new();
                    let _ = socket.read_to_end(&mut bytes).await;
                    sink.lock().unwrap().push(bytes);
                });
            }
        });
        FakePrinter { address, received }
    }

    /// The bytes of every finished connection so far.
    pub fn received(&self) -> Vec<Vec<u8>> {
        self.received.lock().unwrap().clone()
    }
}
