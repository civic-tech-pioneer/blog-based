//! Private state and a capped, awaited HTTPS GET (TECHNICAL 4, 5.8).
use serde::Serialize;
use serde::de::DeserializeOwned;

pub(crate) const MAX_BYTES: usize = 4 * 1024 * 1024;

#[cfg(not(test))]
mod imp {
    use super::MAX_BYTES;
    use crate::wasi::http::types::{Fields, Request, Response, Scheme};
    use crate::watane::host::state;
    use crate::wit_future;
    use wit_bindgen::rt::async_support::StreamResult;

    pub fn get(key: &str) -> Option<Vec<u8>> {
        state::get(key).expect("state read")
    }
    pub fn put(key: &str, value: &[u8]) {
        state::put(key, value).expect("state write");
    }
    pub fn commit() -> Result<(), String> {
        state::commit().map_err(|e| format!("state commit failed: {e:?}"))
    }
    pub async fn http_get(url: &str) -> Result<(u16, Vec<u8>), String> {
        let rest = url
            .strip_prefix("https://raw.githubusercontent.com/")
            .ok_or("the address is not allowed")?;
        let (trailers_writer, trailers) = wit_future::new(|| Ok(None));
        drop(trailers_writer);
        let (request, _sent) = Request::new(Fields::new(), None, trailers, None);
        request
            .set_scheme(Some(&Scheme::Https))
            .map_err(|_| "the request is invalid")?;
        request
            .set_authority(Some("raw.githubusercontent.com"))
            .map_err(|_| "the request is invalid")?;
        request
            .set_path_with_query(Some(&format!("/{rest}")))
            .map_err(|_| "the request is invalid")?;
        let response = crate::wasi::http::client::send(request)
            .await
            .map_err(|e| format!("the read failed: {e:?}"))?;
        let status = response.get_status_code();
        let (done_writer, done) = wit_future::new(|| Ok(()));
        drop(done_writer);
        let (mut body, trailers) = Response::consume_body(response, done);
        let mut bytes = Vec::new();
        loop {
            let capacity = (MAX_BYTES + 1 - bytes.len()).min(64 * 1024);
            let (result, chunk) = body.read(Vec::with_capacity(capacity)).await;
            bytes.extend_from_slice(&chunk);
            if bytes.len() > MAX_BYTES {
                return Err("above 4 MiB".into());
            }
            match result {
                StreamResult::Complete(_) => {},
                StreamResult::Dropped => break,
                StreamResult::Cancelled => return Err("the read was cancelled".into()),
            }
        }
        trailers
            .await
            .map_err(|e| format!("the read failed: {e:?}"))?;
        Ok((status, bytes))
    }
}

#[cfg(test)]
pub(crate) mod imp {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    thread_local! {
        pub static STATE: RefCell<BTreeMap<String, Vec<u8>>> = RefCell::new(BTreeMap::new());
        pub static REPLIES: RefCell<BTreeMap<String, Result<(u16, Vec<u8>), String>>> = RefCell::new(BTreeMap::new());
        pub static GETS: RefCell<Vec<String>> = RefCell::new(Vec::new());
    }
    pub fn get(key: &str) -> Option<Vec<u8>> {
        STATE.with(|s| s.borrow().get(key).cloned())
    }
    pub fn put(key: &str, value: &[u8]) {
        STATE.with(|s| {
            s.borrow_mut().insert(key.into(), value.to_vec());
        });
    }
    pub fn commit() -> Result<(), String> {
        Ok(())
    }
    pub async fn http_get(url: &str) -> Result<(u16, Vec<u8>), String> {
        if !url.starts_with("https://raw.githubusercontent.com/") {
            return Err("the address is not allowed".into());
        }
        GETS.with(|g| g.borrow_mut().push(url.into()));
        let response = REPLIES
            .with(|r| r.borrow().get(url).cloned())
            .unwrap_or(Ok((404, vec![])));
        match response {
            Ok((_, ref body)) if body.len() > super::MAX_BYTES => Err("above 4 MiB".into()),
            other => other,
        }
    }
    pub fn reset() {
        STATE.with(|s| s.borrow_mut().clear());
        REPLIES.with(|s| s.borrow_mut().clear());
        GETS.with(|s| s.borrow_mut().clear());
    }
    pub fn reply(url: &str, response: Result<(u16, Vec<u8>), String>) {
        REPLIES.with(|r| {
            r.borrow_mut().insert(url.into(), response);
        });
    }
    pub fn gets() -> Vec<String> {
        GETS.with(|g| g.borrow().clone())
    }
}

pub(crate) use imp::{commit, get, http_get, put};
pub(crate) fn get_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_slice(&get(key)?).ok()
}
pub(crate) fn put_json<T: Serialize>(key: &str, value: &T) {
    put(
        key,
        &serde_json::to_vec(value).expect("state values encode"),
    );
}
