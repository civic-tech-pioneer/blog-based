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
        https_stream::start(&request).map_err(|e| {
            use crate::watane::host::claude_types::StartError as E;
            let why = match e {
                E::Destination => "the address is not allowed",
                E::Full => "too many reads are open",
                E::TooLarge => "the request is too large",
                _ => "the host refused it",
            };
            why.to_string()
        })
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

pub(crate) fn get_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_slice(&get(key)?).ok()
}

pub(crate) fn put_json<T: Serialize>(key: &str, value: &T) {
    put(key, &serde_json::to_vec(value).expect("state values encode"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn p3_1_a_start_error_is_not_debug_text() {
        assert!(!include_str!("kv.rs").contains(concat!("{e", ":?}")));
    }
}
