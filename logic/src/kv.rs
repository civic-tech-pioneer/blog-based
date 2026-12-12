//! Private state and a capped, awaited HTTPS GET (TECHNICAL 4, 5.8).
use serde::Serialize;
use serde::de::DeserializeOwned;

pub(crate) use crate::format::MAX_BYTES;
fn append_capped(bytes: &mut Vec<u8>, chunk: &[u8]) -> Result<(), String> {
    bytes.extend_from_slice(chunk);
    if bytes.len() > MAX_BYTES {
        return Err("above 1 MiB".into());
    }
    Ok(())
}
pub(crate) struct Transaction;
pub(crate) fn transaction() -> Transaction {
    #[cfg(test)]
    imp::begin();
    Transaction
}
impl Drop for Transaction {
    fn drop(&mut self) {
        #[cfg(test)]
        imp::rollback();
    }
}

#[cfg(not(test))]
mod imp {
    use super::MAX_BYTES;
    use crate::wasi::http::types::{ErrorCode, Fields, Request, Response, Scheme};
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
        state::commit().map_err(|_| "state commit failed; try again".into())
    }
    fn read_error(e: ErrorCode) -> String {
        let cause = match e {
            ErrorCode::ConnectionTerminated => "the connection ended early",
            ErrorCode::ConnectionRefused => "the connection was refused",
            ErrorCode::ConnectionTimeout
            | ErrorCode::ConnectionReadTimeout
            | ErrorCode::HttpResponseTimeout => "the connection timed out",
            ErrorCode::DnsError(_) | ErrorCode::DnsTimeout => {
                "the writer's host could not be found"
            }
            ErrorCode::TlsCertificateError
            | ErrorCode::TlsProtocolError
            | ErrorCode::TlsAlertReceived(_) => "the secure connection failed",
            ErrorCode::HttpRequestDenied => {
                "the backend redirected or the host refused the address"
            }
            ErrorCode::HttpResponseBodySize(_) => return "above 1 MiB".into(),
            _ => "the network request failed",
        };
        format!("the read failed: {cause}")
    }
    pub async fn http_get(url: &str) -> Result<(u16, Vec<u8>), String> {
        let rest = super::raw_path(url)?;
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
            .map_err(read_error)?;
        let status = response.get_status_code();
        let (done_writer, done) = wit_future::new(|| Ok(()));
        drop(done_writer);
        let (mut body, trailers) = Response::consume_body(response, done);
        let mut bytes = Vec::new();
        loop {
            let capacity = (MAX_BYTES + 1 - bytes.len()).min(64 * 1024);
            let (result, chunk) = body.read(Vec::with_capacity(capacity)).await;
            super::append_capped(&mut bytes, &chunk)?;
            match result {
                StreamResult::Complete(_) => {}
                StreamResult::Dropped => break,
                StreamResult::Cancelled => return Err("the read was cancelled".into()),
            }
        }
        trailers.await.map_err(read_error)?;
        Ok((status, bytes))
    }
}

#[cfg(test)]
pub(crate) mod imp {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::collections::BTreeSet;
    thread_local! {
        pub static STATE: RefCell<BTreeMap<String, Vec<u8>>> = RefCell::new(BTreeMap::new());
        static PENDING: RefCell<Option<BTreeMap<String, Vec<u8>>>> = RefCell::new(None);
        static HOLD: RefCell<BTreeSet<String>> = RefCell::new(BTreeSet::new());
        pub static REPLIES: RefCell<BTreeMap<String, Result<(u16, Vec<u8>), String>>> = RefCell::new(BTreeMap::new());
        pub static GETS: RefCell<Vec<String>> = RefCell::new(Vec::new());
    }
    pub fn get(key: &str) -> Option<Vec<u8>> {
        if let Some(value) = PENDING.with(|p| p.borrow().as_ref().and_then(|m| m.get(key).cloned()))
        {
            return Some(value);
        }
        STATE.with(|s| s.borrow().get(key).cloned())
    }
    pub fn put(key: &str, value: &[u8]) {
        if PENDING.with(|p| p.borrow().is_some()) {
            PENDING.with(|p| {
                p.borrow_mut()
                    .as_mut()
                    .unwrap()
                    .insert(key.into(), value.to_vec());
            });
            return;
        }
        STATE.with(|s| {
            s.borrow_mut().insert(key.into(), value.to_vec());
        });
    }
    pub fn commit() -> Result<(), String> {
        PENDING.with(|p| {
            if let Some(pending) = p.borrow_mut().as_mut() {
                STATE.with(|s| s.borrow_mut().extend(std::mem::take(pending)));
            }
        });
        Ok(())
    }
    pub fn begin() {
        PENDING.with(|p| *p.borrow_mut() = Some(BTreeMap::new()));
    }
    pub fn rollback() {
        PENDING.with(|p| *p.borrow_mut() = None);
    }
    pub fn hold(url: &str) {
        HOLD.with(|h| {
            h.borrow_mut().insert(url.into());
        });
    }
    pub fn unhold(url: &str) {
        HOLD.with(|h| {
            h.borrow_mut().remove(url);
        });
    }
    pub async fn http_get(url: &str) -> Result<(u16, Vec<u8>), String> {
        super::raw_path(url)?;
        GETS.with(|g| g.borrow_mut().push(url.into()));
        if HOLD.with(|h| h.borrow().contains(url)) {
            std::future::pending::<()>().await;
        }
        let response = REPLIES
            .with(|r| r.borrow().get(url).cloned())
            .unwrap_or(Ok((404, vec![])));
        let (status, body) = response?;
        let mut bytes = Vec::new();
        for chunk in body.chunks(64 * 1024) {
            super::append_capped(&mut bytes, chunk)?;
        }
        Ok((status, bytes))
    }
    pub fn reset() {
        STATE.with(|s| s.borrow_mut().clear());
        rollback();
        HOLD.with(|h| h.borrow_mut().clear());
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
fn raw_path(url: &str) -> Result<&str, String> {
    url.strip_prefix("https://raw.githubusercontent.com/")
        .filter(|path| !path.is_empty())
        .ok_or_else(|| "the address is not allowed".into())
}
#[cfg(test)]
mod boundary_tests {
    use super::*;
    #[test]
    fn one_mib_cap_and_exact_authority() {
        assert_eq!(MAX_BYTES, 1 << 20);
        assert!(raw_path("https://raw.githubusercontent.com/a/b").is_ok());
        assert!(raw_path("https://raw.githubusercontent.com.evil/a/b").is_err());
        assert!(raw_path("https://raw.githubusercontent.com/").is_err());
    }
    #[test]
    fn fake_http_cap() {
        imp::reset();
        let url = "https://raw.githubusercontent.com/a/b";
        imp::reply(url, Ok((200, vec![b'x'; MAX_BYTES])));
        assert_eq!(poll_now(imp::http_get(url)).unwrap().1.len(), MAX_BYTES);
        imp::reply(url, Ok((200, vec![b'x'; MAX_BYTES + 1])));
        assert_eq!(poll_now(imp::http_get(url)).unwrap_err(), "above 1 MiB");
    }
    #[test]
    fn ac2_production_chunk_cap_at_boundary() {
        let mut bytes = vec![b'x'; MAX_BYTES - 1];
        append_capped(&mut bytes, b"y").unwrap();
        assert_eq!(bytes.len(), MAX_BYTES); // F-FOLLOW-8
        assert_eq!(append_capped(&mut bytes, b"z"), Err("above 1 MiB".into())); // F-FOLLOW-8
    }
    fn poll_now<T>(f: impl std::future::Future<Output = T>) -> T {
        use std::task::{Context, Poll, Waker};
        let mut f = std::pin::pin!(f);
        match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("fake pending"),
        }
    }
}
pub(crate) fn get_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_slice(&get(key)?).ok()
}
pub(crate) fn put_json<T: Serialize>(key: &str, value: &T) {
    put(
        key,
        &serde_json::to_vec(value).expect("state values encode"),
    );
}
