//! Fetches the map images that go on tickets, and keeps them: a team's map
//! doesn't change during a contest.

use anyhow::Context;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

/// A ticket waits this long for its map before printing without one.
const TIMEOUT: Duration = Duration::from_secs(3);

pub struct Maps {
    client: reqwest::Client,
    /// By URL, so a changed map URL setting fetches anew.
    cache: Mutex<HashMap<String, Vec<u8>>>,
}

impl Default for Maps {
    fn default() -> Self {
        Self::new()
    }
}

impl Maps {
    pub fn new() -> Self {
        Maps {
            client: reqwest::Client::builder()
                .timeout(TIMEOUT)
                .build()
                .expect("a client with only a timeout builds"),
            cache: Mutex::default(),
        }
    }

    /// The image at `url`, from the cache after the first success. Failures
    /// aren't kept, so the next ticket tries again.
    pub async fn fetch(&self, url: &str) -> anyhow::Result<Vec<u8>> {
        if let Some(image) = self.cache.lock().unwrap().get(url) {
            return Ok(image.clone());
        }
        let image = self
            .client
            .get(url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .with_context(|| format!("fetching the map {url}"))?
            .bytes()
            .await
            .with_context(|| format!("reading the map {url}"))?
            .to_vec();
        self.cache
            .lock()
            .unwrap()
            .insert(url.to_string(), image.clone());
        Ok(image)
    }
}
