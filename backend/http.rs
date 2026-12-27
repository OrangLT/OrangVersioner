use std::env;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::de::DeserializeOwned;
use ureq::{Agent, Error};

// tries per address
const ATTEMPTS: u32 = 3;

pub struct Client {
    agent: Agent,
    github_token: Option<String>,
}

// empty counts as missing
fn variable(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

impl Client {
    pub fn new() -> Self {
        let user_agent = variable("COLLECTOR_USER_AGENT")
            .unwrap_or_else(|| "package-version-collector/1.0".to_string());
        let config = Agent::config_builder()
            // http is refused
            .https_only(true)
            .timeout_global(Some(Duration::from_secs(20)))
            .user_agent(user_agent)
            .build();
        Self {
            agent: config.into(),
            github_token: variable("GITHUB_TOKEN"),
        }
    }

    fn request(&self, url: &str) -> Result<String, Error> {
        let mut request = self.agent.get(url);
        if let Some(token) = &self.github_token
            // token only for github
            && url.starts_with("https://api.github.com/")
        {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        request.call()?.body_mut().read_to_string()
    }

    pub fn text(&self, url: &str) -> Result<String> {
        self.find(url)?
            .with_context(|| format!("HTTP 404 from {}", host(url)))
    }

    // none means 404
    fn find(&self, url: &str) -> Result<Option<String>> {
        let host = host(url);
        let mut attempt = 1;
        loop {
            match self.request(url) {
                Ok(body) => return Ok(Some(body)),
                Err(Error::StatusCode(404)) => return Ok(None),
                // no retry, permanent error
                Err(Error::StatusCode(code)) if code < 500 && code != 429 => {
                    bail!("HTTP {code} from {host}")
                }
                Err(error) if attempt == ATTEMPTS => {
                    return Err(error).with_context(|| format!("no answer from {host}"));
                }
                // wait longer each time
                Err(_) => sleep(Duration::from_millis(1500) * attempt),
            }
            attempt += 1;
        }
    }

    pub fn json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        parse(&self.text(url)?, url)
    }

    pub fn find_json<T: DeserializeOwned>(&self, url: &str) -> Result<Option<T>> {
        self.find(url)?.map(|text| parse(&text, url)).transpose()
    }
}

// only domain, for errors
fn host(url: &str) -> &str {
    url.split('/').nth(2).unwrap_or(url)
}

fn parse<T: DeserializeOwned>(text: &str, url: &str) -> Result<T> {
    serde_json::from_str(text).with_context(|| format!("unexpected answer from {}", host(url)))
}

// safe inside url
pub fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::encode;

    #[test]
    fn reserved_characters_are_encoded() {
        assert_eq!(encode("gtk+@1.0-x"), "gtk%2B%401.0-x");
    }
}