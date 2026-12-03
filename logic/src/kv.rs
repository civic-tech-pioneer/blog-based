//! The mod's private state (TECHNICAL 4) and its one network start (TECHNICAL 5.8), behind
//! functions that unit tests replace with an in-memory map and a recorded list of requests.

use serde::Serialize;
use serde::de::DeserializeOwned;

#[cfg(not(test))]
mod imp {
    use crate::watane::host::{host_info, https_stream, state, streams};

    pub fn get(key: &str) -> Option<Vec<u8>> {
        state::get(key)
    }
    pub fn put(key: &str, value: &[u8]) {
        state::put(key, value)
    }
    pub fn delete(key: &str) {
        state::delete(key)
    }
    /// Starts a GET of `url`; the answer comes as a stream (TECHNICAL 5.8).
    pub fn start_get(url: &str) -> Result<String, String> {
        let request = serde_json::json!({"url": url, "method": "GET"}).to_string();
        https_stream::start(&request).map_err(|e| super::start_error_words(&e).to_string())
    }
    /// Stops a stream whose answer is no longer wanted.
    pub fn cancel(stream: &str) {
        streams::cancel(stream)
    }
    /// The host's start number: a read begun under another one has lost its streams.
    pub fn generation() -> u64 {
        host_info::generation()
    }
}

#[cfg(test)]
pub(crate) mod imp {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    thread_local! {
        pub static STATE: RefCell<BTreeMap<String, Vec<u8>>> = RefCell::new(BTreeMap::new());
        /// The GETs started, as (stream id, url).
        pub static GETS: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
        pub static GENERATION: RefCell<u64> = const { RefCell::new(1) };
        /// When set, the next `start_get` fails with this error (and records no GET).
        pub static FAIL_NEXT: RefCell<Option<String>> = const { RefCell::new(None) };
    }

    pub fn get(key: &str) -> Option<Vec<u8>> {
        STATE.with(|s| s.borrow().get(key).cloned())
    }
    pub fn put(key: &str, value: &[u8]) {
        STATE.with(|s| s.borrow_mut().insert(key.to_string(), value.to_vec()));
    }
    pub fn delete(key: &str) {
        STATE.with(|s| s.borrow_mut().remove(key));
    }
    pub fn start_get(url: &str) -> Result<String, String> {
        if let Some(e) = FAIL_NEXT.with(|f| f.borrow_mut().take()) {
            return Err(e);
        }
        GETS.with(|g| {
            let mut g = g.borrow_mut();
            let id = format!("s{}", g.len() + 1);
            g.push((id.clone(), url.to_string()));
            Ok(id)
        })
    }
    pub fn cancel(_stream: &str) {}
    pub fn generation() -> u64 {
        GENERATION.with(|g| *g.borrow())
    }
    /// Clears the state and the recorded GETs (each test starts fresh).
    pub fn reset() {
        STATE.with(|s| s.borrow_mut().clear());
        GETS.with(|g| g.borrow_mut().clear());
        GENERATION.with(|g| *g.borrow_mut() = 1);
        FAIL_NEXT.with(|f| *f.borrow_mut() = None);
    }
    /// Makes the next `start_get` fail with `e`.
    pub fn fail_next_get(e: &str) {
        FAIL_NEXT.with(|f| *f.borrow_mut() = Some(e.to_string()));
    }
    /// The GETs started so far.
    pub fn gets() -> Vec<(String, String)> {
        GETS.with(|g| g.borrow().clone())
    }
}

pub(crate) use imp::{cancel, delete, generation, get, put, start_get};

use crate::watane::host::claude_types::StartError;

/// The words for a network start the host refused (TECHNICAL 5.8): the person's words, never the
/// host's debug text.
pub(crate) fn start_error_words(e: &StartError) -> &'static str {
    match e {
        StartError::Destination => "the address is not allowed",
        StartError::Full => "too many reads are open",
        StartError::TooLarge => "the request is too large",
        _ => "the host refused it",
    }
}

pub(crate) fn get_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_slice(&get(key)?).ok()
}

pub(crate) fn put_json<T: Serialize>(key: &str, value: &T) {
    put(key, &serde_json::to_vec(value).expect("state values encode"));
}

#[cfg(test)]
mod tests {
    use super::start_error_words;
    use crate::watane::host::claude_types::{BadLaunch, StartError};

    #[test]
    fn ac2_destination_says_the_address_is_not_allowed() {
        assert_eq!(start_error_words(&StartError::Destination), "the address is not allowed");
    }
    #[test]
    fn ac2_full_says_too_many_reads_are_open() {
        assert_eq!(start_error_words(&StartError::Full), "too many reads are open");
    }
    #[test]
    fn ac2_too_large_says_the_request_is_too_large() {
        assert_eq!(start_error_words(&StartError::TooLarge), "the request is too large");
    }
    #[test]
    fn ac2_any_other_says_the_host_refused_it() {
        let others = [
            StartError::BadLaunch(BadLaunch { field: "url".into(), reason: "bad".into() }),
            StartError::ForbiddenHeader("cookie".into()),
            StartError::NotOwner,
            StartError::NotDirect,
        ];
        for e in &others {
            assert_eq!(start_error_words(e), "the host refused it");
        }
    }
}
