//! Client for the DOMjudge REST API.

use anyhow::Context;
use bode_core::settings::DomjudgeConnection;
use reqwest::Method;
use serde::de::DeserializeOwned;
use std::fmt;
use std::sync::LazyLock;
use std::time::Duration;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
/// For the lists that grow with the contest: every submission and judgement.
const BULK_TIMEOUT: Duration = Duration::from_secs(20);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// The event feed sends a keep-alive every 10 seconds.
const READ_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, PartialEq)]
pub struct Config {
    pub base_url: String,
    pub user: String,
    pub password: String,
    pub contest_id: String,
}

impl Config {
    /// The config after a save on the settings page. An empty or missing
    /// `password` keeps the current one, so it never has to go to the browser.
    pub fn from_settings(
        connection: DomjudgeConnection,
        password: Option<String>,
        current: Option<&Config>,
    ) -> anyhow::Result<Config> {
        let connection = connection.normalized();
        connection.validate().map_err(anyhow::Error::msg)?;
        let password = match password.filter(|p| !p.is_empty()) {
            Some(new) => new,
            None => {
                let current = current.context("The password is empty.")?;
                // Else the stored password would go to whatever URL or user was typed.
                anyhow::ensure!(
                    current.base_url == connection.base_url && current.user == connection.user,
                    "Enter the password again when you change the URL or username."
                );
                current.password.clone()
            }
        };
        Ok(Config {
            base_url: connection.base_url,
            user: connection.user,
            password,
            contest_id: connection.contest_id,
        })
    }

    /// Whether both point at the same contest, wherever the user or password differ.
    pub fn same_contest(&self, other: &Config) -> bool {
        (&self.base_url, &self.contest_id) == (&other.base_url, &other.contest_id)
    }

    /// What the settings page may see: everything except the password.
    pub fn connection(&self) -> DomjudgeConnection {
        DomjudgeConnection {
            base_url: self.base_url.clone(),
            user: self.user.clone(),
            contest_id: self.contest_id.clone(),
        }
    }
}

// Written by hand so the password never ends up in logs or test output.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("base_url", &self.base_url)
            .field("user", &self.user)
            .field("password", &"***")
            .field("contest_id", &self.contest_id)
            .finish()
    }
}

/// One HTTP client for every [`Client`]: they are made on each refresh, and a
/// shared one keeps its connections open. No total timeout here: it would cut
/// off the event feed.
static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
        .build()
        .expect("a client with only timeouts builds")
});

pub struct Client {
    http: reqwest::Client,
    config: Config,
}

impl Client {
    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn new(config: Config) -> Self {
        Client {
            http: HTTP.clone(),
            config,
        }
    }

    fn url(&self, path: &str) -> String {
        format!(
            "{}/api/v4/contests/{}/{}",
            self.config.base_url.trim_end_matches('/'),
            self.config.contest_id,
            path
        )
    }

    fn request(&self, method: Method, path: &str) -> reqwest::RequestBuilder {
        self.http
            .request(method, self.url(path))
            .basic_auth(&self.config.user, Some(&self.config.password))
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        timeout: Duration,
    ) -> Result<T, reqwest::Error> {
        self.request(Method::GET, path)
            .timeout(timeout)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn fetch_balloons(
        &self,
    ) -> Result<Vec<bode_core::domjudge::Balloon>, reqwest::Error> {
        self.get("balloons", REQUEST_TIMEOUT).await
    }

    pub async fn fetch_teams(&self) -> Result<Vec<bode_core::domjudge::Team>, reqwest::Error> {
        self.get("teams", REQUEST_TIMEOUT).await
    }

    pub async fn fetch_submissions(
        &self,
    ) -> Result<Vec<bode_core::domjudge::Submission>, reqwest::Error> {
        self.get("submissions", BULK_TIMEOUT).await
    }

    pub async fn fetch_judgements(
        &self,
    ) -> Result<Vec<bode_core::domjudge::Judgement>, reqwest::Error> {
        self.get("judgements", BULK_TIMEOUT).await
    }

    pub async fn fetch_groups(&self) -> Result<Vec<bode_core::domjudge::Group>, reqwest::Error> {
        self.get("groups", REQUEST_TIMEOUT).await
    }

    pub async fn fetch_contest_state(
        &self,
    ) -> Result<bode_core::domjudge::ContestState, reqwest::Error> {
        self.get("state", REQUEST_TIMEOUT).await
    }

    /// `/undone` is on DOMjudge `main`, but missing from older `bleeding` images.
    pub async fn set_balloon_delivered(
        &self,
        balloon_id: u32,
        delivered: bool,
    ) -> Result<(), reqwest::Error> {
        let action = if delivered { "done" } else { "undone" };
        self.request(Method::POST, &format!("balloons/{balloon_id}/{action}"))
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    /// A response that never ends: one line per event. Only the events that
    /// change balloons; the feed's per-test-case `runs` are most of its traffic.
    pub async fn open_event_feed(&self) -> Result<reqwest::Response, reqwest::Error> {
        self.request(Method::GET, "event-feed?types=judgements,state")
            .send()
            .await?
            .error_for_status()
    }
}
