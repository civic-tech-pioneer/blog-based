//! Following (TECHNICAL 4.1, 5.5, 5.8, 5.9): writers followed by address, and their published
//! versions kept as first read. A read of GitHub is asynchronous: `refresh` starts a GET over
//! `watane:host/https-stream`, and the host delivers each answer to `stream-sink` in later calls.
//!
//! Boundary B1 (TECHNICAL 6): everything a stream delivers is untrusted. A body is held only up to
//! 4 MiB, an index passes the reader rules before anything of it is written, a text is kept only
//! when its SHA-256 is the index's, and a kept text is never rewritten.

use crate::codec::sha256_hex;
use crate::exports::mods::blog_based::following::{Followed, Guest, Progress, Writer as WitWriter};
use crate::exports::mods::blog_based::posts::{Post, Summary};
use crate::exports::watane::host::stream_sink;
use crate::format::{self, Index, Repo, Writer, MAX_BYTES};
use crate::kv::{self, get_json, put_json};
use crate::watane::host::streams::{Item, Outcome, SinkOutcome};
use crate::Mod;
use serde::{Deserialize, Serialize};

/// Texts read at once per writer; the host allows 32 open streams per mod.
pub(crate) const IN_FLIGHT: usize = 4;
/// At most this many skipped versions are named in `error`; the rest are counted.
const NAMED: usize = 10;
const CHANNEL_LATER: &str = "following a watane channel comes in a later version of blog-based";

/// `writer/<k>` (TECHNICAL 4.1).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub(crate) struct WriterState {
    pub address: String,
    pub name: String,
    pub posts: Vec<KeptPost>,
    pub error: Option<String>,
    pub changed: Vec<(String, u32)>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(crate) struct KeptPost {
    pub id: String,
    pub latest: u32,
    pub title: String,
}

/// `read/<k>`: a read in progress.
#[derive(Serialize, Deserialize, Default)]
struct ReadState {
    generation: u64,
    index: Option<String>,
    queue: Vec<Wanted>,
    in_flight: Vec<String>,
    skipped: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Wanted {
    id: String,
    version: u32,
    sha256: String,
    title: String,
}

/// `stream/<id>`: what a stream reads, and what it has delivered so far (body chunks at
/// `stream/<id>/<i>`).
#[derive(Serialize, Deserialize)]
struct StreamState {
    k: usize,
    text: Option<Wanted>,
    status: Option<u16>,
    size: usize,
    chunks: u32,
    over: bool,
}

impl Guest for Mod {
    fn follow(address: String) -> Result<WitWriter, String> {
        let writer = format::parse_address(&address)?;
        let id = writer.id();
        let mut all = writer_ids();
        let k = match all.iter().position(|w| *w == id) {
            Some(i) => i + 1,
            None => {
                all.push(id.clone());
                put_json("writers", &all);
                let a = writer.address();
                put_json(&key(all.len()), &WriterState { name: a.clone(), address: a, ..Default::default() });
                all.len()
            }
        };
        Ok(wit_writer(k, &id))
    }

    fn writers() -> Vec<WitWriter> {
        writer_ids().iter().enumerate().map(|(i, id)| wit_writer(i + 1, id)).collect()
    }

    fn refresh(writer: String) -> Result<Progress, String> {
        let k = find(&writer)?;
        let mut w = state(k);
        let repo = match format::parse_address(&w.address) {
            Ok(Writer::Github(repo)) => repo,
            _ => {
                // capped keeps one path for every kept error; this constant is short (review S231 P1.4).
                w.error = Some(capped(CHANNEL_LATER.into()));
                put_json(&key(k), &w);
                return Ok(Progress { kept: 0, remaining: 0, error: w.error });
            }
        };
        let remaining = remaining(k);
        if let Some(r) = get_json::<ReadState>(&read_key(k)) {
            if r.generation == kv::generation() {
                return Ok(Progress { kept: 0, remaining, error: None });
            }
        }
        match kv::start_get(&format::raw_url(&repo, "index.json")) {
            Ok(s) => {
                put_json(&stream_key(&s), &StreamState { k, text: None, status: None, size: 0, chunks: 0, over: false });
                put_json(
                    &read_key(k),
                    &ReadState { generation: kv::generation(), index: Some(s), ..Default::default() },
                );
                Ok(Progress { kept: 0, remaining, error: None })
            }
            Err(e) => {
                w.error = Some(capped(format!("{}: the read could not start: {e}", w.address)));
                put_json(&key(k), &w);
                Ok(Progress { kept: 0, remaining, error: w.error })
            }
        }
    }

    fn read(writer: String, id: String, version: Option<u32>) -> Result<Followed, String> {
        let k = find(&writer)?;
        let w = state(k);
        let post = w.posts.iter().find(|p| p.id == id).ok_or_else(|| format!("{writer} has no post {id}"))?;
        let n = version.unwrap_or(post.latest);
        let text = kv::get(&format!("{}/{id}/{n}", key(k)))
            .and_then(|b| String::from_utf8(b).ok())
            .ok_or_else(|| format!("{writer}'s post {id} has no version {n}"))?;
        let title: String = get_json(&format!("{}/{id}/{n}/title", key(k))).unwrap_or_default();
        Ok(Followed {
            post: Post { id: id.clone(), version: n, latest: post.latest, title, text },
            changed: w.changed.contains(&(id, n)),
        })
    }
}

impl stream_sink::Guest for Mod {
    fn items(s: String, items: Vec<Item>) -> SinkOutcome {
        let Some(mut st) = get_json::<StreamState>(&stream_key(&s)) else {
            return SinkOutcome::Taken;
        };
        for item in items {
            if st.over {
                break;
            }
            if st.status.is_none() {
                st.status = status(&item.body);
                continue;
            }
            st.size += item.body.len();
            if st.size > MAX_BYTES {
                st.over = true;
                drop_chunks(&s, st.chunks);
                st.chunks = 0;
                kv::cancel(&s);
                break;
            }
            kv::put(&format!("{}/{}", stream_key(&s), st.chunks), &item.body);
            st.chunks += 1;
        }
        put_json(&stream_key(&s), &st);
        SinkOutcome::Taken
    }

    fn ended(s: String, outcome: Outcome) {
        let Some(st) = get_json::<StreamState>(&stream_key(&s)) else {
            return;
        };
        let mut body = Vec::with_capacity(st.size.min(MAX_BYTES));
        for i in 0..st.chunks {
            body.extend(kv::get(&format!("{}/{i}", stream_key(&s))).unwrap_or_default());
        }
        drop_chunks(&s, st.chunks);
        kv::delete(&stream_key(&s));
        let Some(mut r) = get_json::<ReadState>(&read_key(st.k)) else {
            return;
        };
        let answer = Answer { closed: matches!(outcome, Outcome::Closed), outcome, status: st.status, over: st.over, body };
        match st.text {
            None if r.index.as_deref() == Some(&s) => index_ended(st.k, r, answer),
            Some(want) if r.in_flight.contains(&s) => {
                r.in_flight.retain(|x| *x != s);
                text_ended(st.k, &mut r, &want, answer);
                next(st.k, r);
            }
            _ => {}
        }
    }
}

/// What one stream answered.
pub(crate) struct Answer {
    pub closed: bool,
    pub outcome: Outcome,
    pub status: Option<u16>,
    pub over: bool,
    pub body: Vec<u8>,
}

impl Answer {
    /// The body of a complete 200 answer, or why there is none.
    fn ok(&self) -> Result<&[u8], String> {
        if self.over {
            return Err("above 4 MiB".into());
        }
        if !self.closed {
            return Err(ended_why(&self.outcome));
        }
        match self.status {
            Some(200) => Ok(&self.body),
            Some(n) => Err(format!("status {n}")),
            None => Err("no answer".into()),
        }
    }
}

/// Why a stream that did not close ended, in words (S231, #33).
fn ended_why(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Cancelled => "the read was cancelled".into(),
        Outcome::IdleTimeout => "the read timed out".into(),
        Outcome::Gone => "the read stopped: the app quit or the grant was withdrawn".into(),
        Outcome::Failed(why) | Outcome::Mismatch(why) | Outcome::ConsentRefused(why) => format!("the read failed: {why}"),
        _ => "the read failed in the host".into(),
    }
}

fn index_ended(k: usize, mut r: ReadState, answer: Answer) {
    let mut w = state(k);
    let result = match answer.ok() {
        Ok(body) => format::read_index(&w.address, body),
        Err(_) if answer.status == Some(404) => {
            let branch = match format::parse_address(&w.address) {
                Ok(Writer::Github(Repo { branch, .. })) => branch,
                _ => String::new(),
            };
            Err(format!(
                "{}: no blog-based/index.json on branch {branch} (is the repository public and pushed?)",
                w.address
            ))
        }
        Err(why) if why == "above 4 MiB" => Err(format!("{}: index.json is above 4 MiB", w.address)),
        Err(why) => Err(format!("{}: {why}", w.address)),
    };
    let index = match result {
        Ok(index) => index,
        Err(e) => {
            // F-FOLLOW-8: the cause is kept, nothing else changes.
            w.error = Some(capped(e));
            put_json(&key(k), &w);
            kv::delete(&read_key(k));
            return;
        }
    };
    w.name = index.name.clone();
    r.index = None;
    r.queue.clear();
    for p in &index.posts {
        for v in &p.versions {
            match kv::get(&format!("{}/{}/{}/sha256", key(k), p.id, v.version)) {
                Some(kept) if kept != v.sha256.as_bytes() => {
                    let c = (p.id.clone(), v.version);
                    if !w.changed.contains(&c) {
                        w.changed.push(c); // F-FOLLOW-7: the first text stays
                    }
                }
                Some(_) => {}
                None => r.queue.push(Wanted {
                    id: p.id.clone(),
                    version: v.version,
                    sha256: v.sha256.clone(),
                    title: v.title.clone(),
                }),
            }
        }
    }
    let json = format::write_index(&index);
    if kv::get(&index_key(k)).as_deref() != Some(json.as_slice()) {
        kv::put(&index_key(k), &json);
    }
    put_json(&key(k), &w);
    next(k, r);
}

fn text_ended(k: usize, r: &mut ReadState, want: &Wanted, answer: Answer) {
    let w = state(k);
    let (id, n) = (&want.id, want.version);
    let text = match answer.ok() {
        Ok(body) if sha256_hex(body) != want.sha256 => Err("does not match its index".to_string()),
        Ok(body) => String::from_utf8(body.to_vec()).map_err(|_| "is not UTF-8 text".to_string()),
        Err(why) => Err(why),
    };
    match text {
        Ok(text) => keep(k, w, want, &text),
        Err(why) => r.skipped.push(format!("{} version {} {why}", id, n)),
    }
}

/// Keeps one version as first read; never rewrites one (F-FOLLOW-9).
fn keep(k: usize, mut w: WriterState, want: &Wanted, text: &str) {
    let base = format!("{}/{}/{}", key(k), want.id, want.version);
    if kv::get(&base).is_some() {
        return;
    }
    kv::put(&base, text.as_bytes());
    kv::put(&format!("{base}/sha256"), want.sha256.as_bytes());
    put_json(&format!("{base}/title"), &want.title);
    match w.posts.iter_mut().find(|p| p.id == want.id) {
        Some(p) if p.latest >= want.version => {}
        Some(p) => {
            p.latest = want.version;
            p.title = want.title.clone();
        }
        None => w.posts.push(KeptPost { id: want.id.clone(), latest: want.version, title: want.title.clone() }),
    }
    put_json(&key(k), &w);
}

/// Starts texts up to `IN_FLIGHT`; ends the read when nothing is left.
fn next(k: usize, mut r: ReadState) {
    while r.in_flight.len() < IN_FLIGHT && !r.queue.is_empty() {
        let want = r.queue.remove(0);
        let repo = match format::parse_address(&state(k).address) {
            Ok(Writer::Github(repo)) => repo,
            _ => return,
        };
        let url = format::raw_url(&repo, &format!("posts/{}/{}.txt", want.id, want.version));
        match kv::start_get(&url) {
            Ok(s) => {
                put_json(
                    &stream_key(&s),
                    &StreamState { k, text: Some(want), status: None, size: 0, chunks: 0, over: false },
                );
                r.in_flight.push(s);
            }
            Err(e) => r.skipped.push(format!("{} version {} could not be read: {e}", want.id, want.version)),
        }
    }
    if r.in_flight.is_empty() {
        let mut w = state(k);
        w.error = skipped(&w.address, &r.skipped).map(capped);
        put_json(&key(k), &w);
        kv::delete(&read_key(k));
    } else {
        put_json(&read_key(k), &r);
    }
}

/// At most this many characters of an error are kept for a writer.
const ERROR_CHARS: usize = 300;

/// Every error kept for a writer goes through here: shown as `format::shown` makes it (no control
/// or direction character), then cut at a character boundary, ending with "…".
fn capped(e: String) -> String {
    let e = format::shown(&e);
    match e.char_indices().nth(ERROR_CHARS - 1) {
        Some((at, _)) if e.chars().count() > ERROR_CHARS => format!("{}…", &e[..at]),
        _ => e,
    }
}

/// The error of a read that skipped versions: the first ten named, the rest counted.
pub(crate) fn skipped(address: &str, skipped: &[String]) -> Option<String> {
    if skipped.is_empty() {
        return None;
    }
    let mut e = format!("{address}: {}", skipped.iter().take(NAMED).cloned().collect::<Vec<_>>().join("; "));
    if skipped.len() > NAMED {
        e.push_str(&format!("; and {} more", skipped.len() - NAMED));
    }
    Some(e)
}

/// The status of a stream's first item, `{"status":<n>,"headers":{...}}`.
fn status(first: &[u8]) -> Option<u16> {
    #[derive(Deserialize)]
    struct First {
        status: u16,
    }
    serde_json::from_slice::<First>(first).ok().map(|f| f.status)
}

fn drop_chunks(s: &str, chunks: u32) {
    for i in 0..chunks {
        kv::delete(&format!("{}/{i}", stream_key(s)));
    }
}

/// Versions of the kept index that are not kept yet.
fn remaining(k: usize) -> u32 {
    let Some(index) = kv::get(&index_key(k)).and_then(|b| serde_json::from_slice::<Index>(&b).ok()) else {
        return 0;
    };
    let mut n = 0;
    for p in &index.posts {
        for v in &p.versions {
            if kv::get(&format!("{}/{}/{}", key(k), p.id, v.version)).is_none() {
                n += 1;
            }
        }
    }
    n
}

fn writer_ids() -> Vec<String> {
    get_json("writers").unwrap_or_default()
}

fn find(writer: &str) -> Result<usize, String> {
    writer_ids().iter().position(|w| w == writer).map(|i| i + 1).ok_or_else(|| format!("not following {writer}"))
}

fn state(k: usize) -> WriterState {
    get_json(&key(k)).unwrap_or_default()
}

fn wit_writer(k: usize, id: &str) -> WitWriter {
    let w = state(k);
    WitWriter {
        id: id.to_string(),
        waiting: id.starts_with("watane:") && w.posts.is_empty(),
        reading: get_json::<ReadState>(&read_key(k)).is_some_and(|r| r.generation == kv::generation()),
        posts: w.posts.iter().map(|p| Summary { id: p.id.clone(), title: p.title.clone(), version: p.latest }).collect(),
        address: w.address,
        name: w.name,
        // An error kept by a build before S231 was not filtered, one before S224 not capped (review S231 A1.1, R2.1).
        error: w.error.map(capped),
    }
}

fn key(k: usize) -> String {
    format!("writer/{k}")
}
fn index_key(k: usize) -> String {
    format!("writer/{k}/index")
}
fn read_key(k: usize) -> String {
    format!("read/{k}")
}
fn stream_key(s: &str) -> String {
    format!("stream/{s}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exports::mods::blog_based::following::Guest as Following;
    use crate::exports::mods::blog_based::posts::Guest as Posts;
    use crate::exports::watane::host::stream_sink::Guest as Sink;
    use crate::format::{IndexPost, Version};
    use crate::kv::imp::{gets, reset};

    const ALICE: &str = "github:alice/notes@main";

    fn deliver(s: &str, status: u16, body: &[u8]) {
        let mut items = vec![Item { seq: 1, body: format!("{{\"status\":{status},\"headers\":{{}}}}").into_bytes() }];
        for (i, c) in body.chunks(65_536).enumerate() {
            items.push(Item { seq: i as u64 + 2, body: c.to_vec() });
        }
        <Mod as Sink>::items(s.into(), items);
        <Mod as Sink>::ended(s.into(), Outcome::Closed);
    }

    fn index(posts: &[(&str, &[&str])]) -> Vec<u8> {
        format::write_index(&Index {
            format: 1,
            writer: ALICE.into(),
            name: "Alice".into(),
            posts: posts
                .iter()
                .map(|(id, texts)| IndexPost {
                    id: id.to_string(),
                    versions: texts
                        .iter()
                        .enumerate()
                        .map(|(i, t)| Version { version: i as u32 + 1, title: format!("T{}", i + 1), sha256: sha256_hex(t.as_bytes()) })
                        .collect(),
                })
                .collect(),
        })
    }

    /// The GETs started after the first `from`.
    fn new_gets(from: usize) -> Vec<(String, String)> {
        gets().into_iter().skip(from).collect()
    }

    fn follow_alice() {
        reset();
        let w = <Mod as Following>::follow("https://github.com/alice/notes".into()).unwrap();
        assert_eq!((w.id.as_str(), w.name.as_str()), (ALICE, ALICE));
    }

    /// Serves every GET from `files` (path under blog-based/ -> (status, body)) until none is left.
    fn serve(files: &[(&str, u16, Vec<u8>)]) {
        let mut done = 0;
        while done < gets().len() {
            let (s, url) = gets()[done].clone();
            done += 1;
            let path = url.split("/blog-based/").nth(1).unwrap();
            match files.iter().find(|(p, _, _)| *p == path) {
                Some((_, status, body)) => deliver(&s, *status, body),
                None => deliver(&s, 404, b"404: Not Found"),
            }
        }
    }

    #[test]
    fn ac1_follow_once_and_no_network() {
        follow_alice();
        let again = <Mod as Following>::follow("github:Alice/Notes".into()).unwrap();
        assert_eq!(again.id, ALICE); // F-FOLLOW-1: both forms of a GitHub address
        assert_eq!(<Mod as Following>::writers().len(), 1);
        assert!(gets().is_empty());
        assert_eq!(
            <Mod as Following>::follow("alice".into()).unwrap_err(),
            "blog-based follows watane:<key>@<base>#blog-based-posts, github:<owner>/<repo>[@<branch>] or https://github.com/<owner>/<repo>"
        ); // F-FOLLOW-2: refused, naming the addresses it accepts
    }

    #[test]
    fn ac2_keeps_every_published_version_in_order() {
        follow_alice();
        let p = <Mod as Following>::refresh(ALICE.into()).unwrap();
        assert_eq!((p.kept, p.remaining, p.error), (0, 0, None));
        assert_eq!(gets()[0].1, "https://raw.githubusercontent.com/alice/notes/main/blog-based/index.json"); // F-FOLLOW-4
        let texts = ["# One\n", "# One\r\nmore\r\n", "two"];
        serve(&[
            ("index.json", 200, index(&[("p1", &texts[..2]), ("p2", &texts[2..])])),
            ("posts/p1/1.txt", 200, texts[0].into()),
            ("posts/p1/2.txt", 200, texts[1].into()),
            ("posts/p2/1.txt", 200, texts[2].into()),
        ]);
        let w = &<Mod as Following>::writers()[0];
        assert_eq!((w.name.as_str(), w.error.clone()), ("Alice", None));
        assert_eq!(w.posts.iter().map(|p| (p.id.as_str(), p.version)).collect::<Vec<_>>(), [("p1", 2), ("p2", 1)]); // F-FOLLOW-4
        // F-FOLLOW-5: each post with the title and number of its latest version.
        assert_eq!(w.posts.iter().map(|p| (p.title.as_str(), p.version)).collect::<Vec<_>>(), [("T2", 2), ("T1", 1)]);
        let f = <Mod as Following>::read(ALICE.into(), "p1".into(), Some(2)).unwrap();
        assert_eq!((f.post.text.as_str(), f.post.title.as_str(), f.changed), (texts[1], "T2", false)); // F-FOLLOW-6
        let f = <Mod as Following>::read(ALICE.into(), "p1".into(), Some(1)).unwrap();
        assert_eq!((f.post.text.as_str(), f.post.title.as_str(), f.post.latest), (texts[0], "T1", 2)); // F-FOLLOW-6
        assert!(kv::get("read/1").is_none() && kv::imp::STATE.with(|s| !s.borrow().keys().any(|k| k.starts_with("stream/"))));
    }

    #[test]
    fn regress_s219_batch_planner() {
        // Texts are read at most IN_FLIGHT at a time, each kept in the call that ends its stream.
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let big: Vec<String> = (0..6).map(|i| format!("{i}{}", "x".repeat(100))).collect();
        let refs: Vec<&str> = big.iter().map(String::as_str).collect();
        deliver("s1", 200, &index(&[("p1", &refs)]));
        assert_eq!(new_gets(1).len(), IN_FLIGHT);
        deliver("s2", 200, big[0].as_bytes());
        assert_eq!(new_gets(1).len(), IN_FLIGHT + 1, "one ended text starts the next");
        assert_eq!(<Mod as Following>::refresh(ALICE.into()).unwrap().remaining, 5, "a read in flight is not started again");
        assert_eq!(gets().len(), IN_FLIGHT + 2);
    }

    #[test]
    fn regress_s219_bad_text_does_not_block() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[
            ("index.json", 200, index(&[("p1", &["a", "b"])])),
            ("posts/p1/1.txt", 200, b"tampered".to_vec()),
            ("posts/p1/2.txt", 200, b"b".to_vec()),
        ]);
        let w = &<Mod as Following>::writers()[0];
        assert_eq!(w.error.as_deref(), Some("github:alice/notes@main: p1 version 1 does not match its index"));
        assert_eq!(w.posts[0].version, 2);
        assert!(<Mod as Following>::read(ALICE.into(), "p1".into(), Some(1)).is_err());
        // The next read tries version 1 again and, now matching, keeps it and clears the error.
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let from = gets().len() - 1;
        serve(&[("index.json", 200, index(&[("p1", &["a", "b"])])), ("posts/p1/1.txt", 200, b"a".to_vec())]);
        assert_eq!(new_gets(from).len(), 2);
        assert_eq!(<Mod as Following>::writers()[0].error, None);
        assert_eq!(<Mod as Following>::read(ALICE.into(), "p1".into(), Some(1)).unwrap().post.text, "a");
    }

    #[test]
    fn ac4_changed_index_keeps_first_text() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["first"])])), ("posts/p1/1.txt", 200, b"first".to_vec())]);
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["edited"])])), ("posts/p1/1.txt", 200, b"edited".to_vec())]);
        let f = <Mod as Following>::read(ALICE.into(), "p1".into(), None).unwrap();
        assert_eq!((f.post.text.as_str(), f.changed), ("first", true)); // F-FOLLOW-7
    }

    #[test]
    fn regress_s219_changed_text_without_index() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["first"])])), ("posts/p1/1.txt", 200, b"first".to_vec())]);
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let from = gets().len();
        serve(&[("index.json", 200, index(&[("p1", &["first"])])), ("posts/p1/1.txt", 200, b"edited".to_vec())]);
        assert_eq!(new_gets(from).len(), 0, "a kept version is not read again");
        let f = <Mod as Following>::read(ALICE.into(), "p1".into(), None).unwrap();
        assert_eq!((f.post.text.as_str(), f.changed), ("first", false));
    }

    #[test]
    fn ac5_failed_read_keeps_what_was_kept() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["a"])])), ("posts/p1/1.txt", 200, b"a".to_vec())]);
        let before = kv::imp::STATE.with(|s| s.borrow().clone());
        let shown = |w: &WitWriter| (w.name.clone(), w.posts.iter().map(|p| (p.id.clone(), p.title.clone(), p.version)).collect::<Vec<_>>());
        let was = shown(&<Mod as Following>::writers()[0]);
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[]);
        let w = &<Mod as Following>::writers()[0];
        assert_eq!(shown(w), was); // F-FOLLOW-8: still lists what it kept
        assert_eq!(
            w.error.as_deref(),
            Some("github:alice/notes@main: no blog-based/index.json on branch main (is the repository public and pushed?)")
        ); // F-FOLLOW-8: says why
        kv::imp::STATE.with(|s| {
            let after = s.borrow();
            for (k, v) in &before {
                if k != "writer/1" {
                    assert_eq!(after.get(k), Some(v), "{k}"); // F-FOLLOW-8: keeps what it kept
                }
            }
        });
        // An index above 4 MiB, a bad index and a failed stream.
        for (status, body, want) in [
            (200, vec![b' '; MAX_BYTES + 1], "github:alice/notes@main: index.json is above 4 MiB"),
            (200, br#"{"format":2}"#.to_vec(), "github:alice/notes@main publishes format 2"),
            (500, vec![], "github:alice/notes@main: status 500"),
        ] {
            <Mod as Following>::refresh(ALICE.into()).unwrap();
            serve(&[("index.json", status, body)]);
            assert_eq!(<Mod as Following>::writers()[0].error.as_deref(), Some(want));
        }
        let s = <Mod as Following>::refresh(ALICE.into()).unwrap();
        let _ = s;
        let id = gets().last().unwrap().0.clone();
        <Mod as Sink>::ended(id, Outcome::Failed("TLS".into()));
        assert_eq!(
            <Mod as Following>::writers()[0].error.as_deref(),
            Some("github:alice/notes@main: the read failed: TLS")
        );
        // A good read clears the error.
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["a"])]))]);
        assert_eq!(<Mod as Following>::writers()[0].error, None);
    }

    #[test]
    fn ac6_read_refusals() {
        follow_alice();
        assert_eq!(<Mod as Following>::read("github:x/y@main".into(), "p1".into(), None).unwrap_err(), "not following github:x/y@main");
        assert_eq!(<Mod as Following>::read(ALICE.into(), "p1".into(), None).unwrap_err(), format!("{ALICE} has no post p1"));
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["a"])])), ("posts/p1/1.txt", 200, b"a".to_vec())]);
        assert_eq!(
            <Mod as Following>::read(ALICE.into(), "p1".into(), Some(2)).unwrap_err(),
            format!("{ALICE}'s post p1 has no version 2")
        );
    }

    #[test]
    fn a_stale_read_of_an_earlier_host_start_is_started_again() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        kv::imp::GENERATION.with(|g| *g.borrow_mut() = 2);
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        assert_eq!(gets().len(), 2);
    }

    #[test]
    fn ac2_a_hostile_index_leaves_a_short_error() {
        let id = "f".repeat(2000);
        let bodies = [
            index(&[(id.as_str(), &[])]),
            format!("{{\"format\":\"{}\"}}", "é".repeat(100_000)).into_bytes(),
        ];
        for body in bodies {
            follow_alice();
            <Mod as Following>::refresh(ALICE.into()).unwrap();
            let s = gets().last().unwrap().0.clone();
            deliver(&s, 200, &body);
            let e = error().expect("an error");
            assert!(e.chars().count() <= 300 && e.starts_with("github:alice/notes@main"), "{e}");
        }
        assert_eq!(capped("ab".into()), "ab");
        assert_eq!(capped("x".repeat(300)), "x".repeat(300));
        assert_eq!(capped("é".repeat(301)).chars().count(), 300);
        assert!(capped("é".repeat(301)).ends_with('…'));
    }

    #[test]
    #[allow(non_snake_case)]
    fn adv_S224_error_carries_direction_chars_and_a_spoofed_address() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let s = gets().last().unwrap().0.clone();
        let evil = "x\u{202E}; github:bob/diary@main: p1 version 1 does not match its index\nkcatta";
        let body = serde_json::json!({"format":1,"writer":"w","name":"Eve","posts":[{"id":evil,"versions":[]}]}).to_string();
        deliver(&s, 200, body.as_bytes());
        let e = error().expect("an error");
        assert!(crate::format::text_rule(&e, 300).is_ok(), "kept error breaks the text rules: {e:?}");
        assert!(!e.contains("github:bob") && !e.contains('\u{202E}') && !e.contains('\n'), "{e:?}");
    }

    #[test]
    #[allow(non_snake_case)]
    fn adv_S231_error_kept_by_an_earlier_build_is_shown_raw() {
        // A writer error kept by S224's build, before errors were filtered (review S231 A1.1).
        follow_alice();
        let mut w = state(1);
        w.error = Some(format!("{ALICE}: x\u{202E}\ngithub:bob/diary@main: p1 version 1 does not match its index"));
        put_json(&key(1), &w);
        let e = <Mod as Following>::writers()[0].error.clone().expect("an error");
        assert!(crate::format::text_rule(&e, 300).is_ok(), "kept error shown raw: {e:?}");
        assert!(!e.contains('\u{202E}') && !e.contains('\n'), "{e:?}");
    }

    #[test]
    #[allow(non_snake_case)]
    fn adv_S231_long_error_kept_before_the_cap_is_shown_whole() {
        // A writer error kept by S222's build, before errors were capped (review S231 R2.1).
        follow_alice();
        let mut w = state(1);
        w.error = Some(format!("{ALICE}: {}", "x".repeat(12_400)));
        put_json(&key(1), &w);
        let e = <Mod as Following>::writers()[0].error.clone().expect("an error");
        assert!(e.chars().count() <= 300 && e.starts_with(ALICE), "{} chars shown", e.chars().count());
    }

    #[test]
    #[allow(non_snake_case)]
    fn regress_S231_capped_at_index_error() {
        // Removing capped where index_ended keeps its error must fail a test (S231 outcome 2). It reads
        // the kept writer/<k>, since writers() caps on the way out too (review S231 F2.1, R2.1).
        reset();
        let a = format!("github:{}/{}@{}", "a".repeat(39), "b".repeat(100), "c".repeat(100));
        let w = <Mod as Following>::follow(a.clone()).unwrap();
        <Mod as Following>::refresh(w.id).unwrap();
        serve(&[]);
        let e = state(1).error.expect("an error kept");
        assert!(e.chars().count() <= 300 && e.starts_with(&a), "{} chars kept: {e}", e.chars().count());
    }

    #[test]
    fn ac2_a_hostile_index_quotes_none_of_its_text() {
        let evil = "\u{202E}github:bob/diary@main: spoof\n";
        let bodies = [
            serde_json::json!({"format": evil}).to_string(),
            serde_json::json!({"format": 1, "writer": "w", "name": "n", "posts": [{"id": "p1", "versions": [{"version": evil, "title": "t", "sha256": "0"}]}]}).to_string(),
            serde_json::json!({"format": 1, "writer": "w", "name": "n", "posts": [{"id": "p1", "versions": evil}]}).to_string(),
        ];
        for body in bodies {
            follow_alice();
            <Mod as Following>::refresh(ALICE.into()).unwrap();
            let s = gets().last().unwrap().0.clone();
            deliver(&s, 200, body.as_bytes());
            let e = error().expect("an error");
            assert!(e.starts_with(ALICE) && !e.contains("bob") && !e.contains("spoof"), "{e:?}");
            assert!(crate::format::text_rule(&e, 300).is_ok(), "{e:?}");
        }
    }

    #[test]
    fn ac3_a_kept_error_passes_the_text_filter() {
        assert_eq!(capped("a\nb".into()), "a\u{FFFD}b");
        assert_eq!(capped("a\u{202E}b\u{2066}".into()), "a\u{FFFD}b\u{FFFD}");
        assert_eq!(capped(" a ".into()), "a");
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let s = gets().last().unwrap().0.clone();
        <Mod as Sink>::ended(s, Outcome::Failed("TLS\nUnknownIssuer\u{202E}".into()));
        assert_eq!(error().as_deref(), Some("github:alice/notes@main: the read failed: TLS\u{FFFD}UnknownIssuer\u{FFFD}"));
    }

    #[test]
    fn ac4_a_failed_read_says_why_in_words() {
        for (outcome, want) in [
            (Outcome::IdleTimeout, "the read timed out"),
            (Outcome::Gone, "the read stopped: the app quit or the grant was withdrawn"),
            (Outcome::Cancelled, "the read was cancelled"),
            (Outcome::Failed("x".into()), "the read failed: x"),
        ] {
            follow_alice();
            <Mod as Following>::refresh(ALICE.into()).unwrap();
            let s = gets().last().unwrap().0.clone();
            <Mod as Sink>::ended(s, outcome);
            let e = error().unwrap();
            assert_eq!(e, format!("{ALICE}: {want}"));
        }
    }

    #[test]
    fn ac1_a_refusal_and_skipped_versions_are_capped() {
        follow_alice();
        kv::imp::fail_next_get(&"x".repeat(1000));
        let p = <Mod as Following>::refresh(ALICE.into()).unwrap().error.unwrap();
        assert!(p.chars().count() == 300 && p.starts_with(ALICE) && p.ends_with('…'), "{p}");
        assert_eq!(error(), Some(p));
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let ids: Vec<String> = (1..=12).map(|i| format!("p{}", 1_000_000_000 + i)).collect();
        let posts: Vec<(&str, &[&str])> = ids.iter().map(|id| (id.as_str(), &["a"][..])).collect();
        serve(&[("index.json", 200, index(&posts))]);
        let e = state(1).error.expect("an error kept");
        assert!(e.chars().count() == 300 && e.starts_with(ALICE) && e.ends_with('…'), "{e}");
    }

    #[test]
    fn ac2_reading_until_the_read_ends() {
        let reading = || <Mod as Following>::writers()[0].reading;
        follow_alice();
        assert!(!reading(), "never refreshed");
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        assert!(reading());
        serve(&[]);
        assert!(!reading(), "a failed index ends the read");
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let s = gets().last().unwrap().0.clone();
        deliver(&s, 200, &index(&[("p1", &["a"])]));
        assert!(reading(), "a text is in flight");
        let t = gets().last().unwrap().0.clone();
        deliver(&t, 200, b"a");
        assert!(!reading(), "the last text ends the read");
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        kv::imp::GENERATION.with(|g| *g.borrow_mut() = 2);
        assert!(!reading(), "a read of an earlier host start is lost");
    }

    #[test]
    fn skipped_names_ten_and_counts_the_rest() {
        let many: Vec<String> = (1..=12).map(|i| format!("p{i} version 1 does not match its index")).collect();
        let e = skipped("w", &many).unwrap();
        assert!(e.contains("p10 version 1") && !e.contains("p11 version") && e.ends_with("; and 2 more"));
    }

    fn kept(id: &str) -> (u32, String) {
        let w = <Mod as Following>::writers().remove(0);
        let p = w.posts.into_iter().find(|p| p.id == id).unwrap();
        (p.version, p.title)
    }

    /// The state without the per-stream keys, which `ended` always removes.
    fn lasting() -> std::collections::BTreeMap<String, Vec<u8>> {
        kv::imp::STATE.with(|s| s.borrow().clone()).into_iter().filter(|(k, _)| !k.starts_with("stream/")).collect()
    }

    fn error() -> Option<String> {
        <Mod as Following>::writers().remove(0).error
    }

    #[test]
    fn p1_1_latest_is_the_highest_kept_version_whatever_the_order() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let texts = ["a", "b", "c"];
        deliver("s1", 200, &index(&[("p1", &texts[..])]));
        let urls: Vec<String> = new_gets(1).into_iter().map(|(s, u)| format!("{s} {}", u.rsplit('/').next().unwrap())).collect();
        assert_eq!(urls, ["s2 1.txt", "s3 2.txt", "s4 3.txt"]);
        deliver("s4", 200, b"c");
        assert_eq!(kept("p1"), (3, "T3".into()));
        deliver("s2", 200, b"a");
        deliver("s3", 200, b"b");
        assert_eq!(kept("p1"), (3, "T3".into()));
        let f = <Mod as Following>::read(ALICE.into(), "p1".into(), None).unwrap();
        assert_eq!((f.post.version, f.post.latest, f.post.text.as_str()), (3, 3, "c"));
    }

    #[test]
    fn p1_1_keep_never_rewrites_a_kept_version() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["first"])])), ("posts/p1/1.txt", 200, b"first".to_vec())]);
        let before = lasting();
        let other = Wanted { id: "p1".into(), version: 1, sha256: sha256_hex(b"other"), title: "Other".into() };
        keep(1, state(1), &other, "other");
        assert_eq!(lasting(), before, "keep writes a version once");
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["other"])])), ("posts/p1/1.txt", 200, b"other".to_vec())]);
        let f = <Mod as Following>::read(ALICE.into(), "p1".into(), Some(1)).unwrap();
        assert_eq!((f.post.text.as_str(), f.changed), ("first", true));
        assert_eq!(kv::get("writer/1/p1/1/sha256").unwrap(), sha256_hex(b"first").into_bytes());
    }

    #[test]
    fn p1_1_a_change_is_named_once() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["first"])])), ("posts/p1/1.txt", 200, b"first".to_vec())]);
        for _ in 0..3 {
            <Mod as Following>::refresh(ALICE.into()).unwrap();
            serve(&[("index.json", 200, index(&[("p1", &["edited"])]))]);
        }
        assert_eq!(state(1).changed, vec![("p1".to_string(), 1)]);
    }

    #[test]
    fn p1_1_a_body_of_4_mib_is_kept_and_one_byte_more_is_dropped() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let (exact, over) = ("x".repeat(MAX_BYTES), "y".repeat(MAX_BYTES + 1));
        deliver("s1", 200, &index(&[("p1", &[exact.as_str(), over.as_str()])]));
        deliver("s2", 200, exact.as_bytes());
        let mut items = vec![Item { seq: 1, body: b"{\"status\":200,\"headers\":{}}".to_vec() }];
        for (i, c) in over.as_bytes().chunks(65_536).enumerate() {
            items.push(Item { seq: i as u64 + 2, body: c.to_vec() });
        }
        <Mod as Sink>::items("s3".into(), items);
        let st: StreamState = get_json("stream/s3").unwrap();
        assert!(st.over && st.chunks == 0);
        assert!(kv::imp::STATE.with(|s| !s.borrow().keys().any(|k| k.starts_with("stream/s3/"))), "its chunks are dropped");
        <Mod as Sink>::ended("s3".into(), Outcome::Closed);
        assert_eq!(error().as_deref(), Some("github:alice/notes@main: p1 version 2 above 4 MiB"));
        assert_eq!(kept("p1").0, 1);
        assert_eq!(<Mod as Following>::read(ALICE.into(), "p1".into(), Some(1)).unwrap().post.text.len(), MAX_BYTES);
        assert!(<Mod as Following>::read(ALICE.into(), "p1".into(), Some(2)).is_err());
    }

    #[test]
    fn p1_1_a_text_that_is_not_utf8_is_skipped() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let bad = vec![0xffu8, 0xfe];
        let version = Version { version: 1, title: "T1".into(), sha256: sha256_hex(&bad) };
        let idx = Index {
            format: 1,
            writer: ALICE.into(),
            name: "Alice".into(),
            posts: vec![IndexPost { id: "p1".into(), versions: vec![version] }],
        };
        serve(&[("index.json", 200, format::write_index(&idx)), ("posts/p1/1.txt", 200, bad)]);
        assert_eq!(error().as_deref(), Some("github:alice/notes@main: p1 version 1 is not UTF-8 text"));
        assert!(kv::get("writer/1/p1/1").is_none() && <Mod as Following>::writers()[0].posts.is_empty());
    }

    #[test]
    fn p1_1_streams_of_a_lost_read_change_nothing() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        deliver("s1", 200, &index(&[("p1", &["a"])]));
        kv::imp::GENERATION.with(|g| *g.borrow_mut() = 2);
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let before = lasting();
        deliver("s2", 200, b"a");
        assert_eq!(lasting(), before, "a text of the replaced read");
        kv::imp::GENERATION.with(|g| *g.borrow_mut() = 3);
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let before = lasting();
        deliver("s3", 200, &index(&[("p1", &["a"])]));
        assert_eq!(lasting(), before, "an index of the replaced read");
        assert_eq!(gets().len(), 4, "and starts no GET");
    }

    #[test]
    fn p1_1_a_read_that_cannot_start_names_why() {
        follow_alice();
        kv::imp::fail_next_get("no grant");
        let want = "github:alice/notes@main: the read could not start: no grant";
        assert_eq!(<Mod as Following>::refresh(ALICE.into()).unwrap().error.as_deref(), Some(want));
        assert_eq!(error().as_deref(), Some(want));
        assert!(kv::get("read/1").is_none() && gets().is_empty());
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        assert_eq!(gets().len(), 1, "nothing in flight blocks the next read");
    }

    #[test]
    fn p1_1_a_text_that_cannot_start_is_skipped() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        kv::imp::fail_next_get("busy");
        deliver("s1", 200, &index(&[("p1", &["a", "b"])]));
        assert_eq!(new_gets(1).len(), 1, "version 2 still starts");
        deliver("s2", 200, b"b");
        let want = "github:alice/notes@main: p1 version 1 could not be read: busy";
        assert_eq!(error().as_deref(), Some(want));
        assert_eq!(kept("p1").0, 2);
        // A read whose only text cannot start ends there.
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        let s = gets().last().unwrap().0.clone();
        kv::imp::fail_next_get("busy");
        deliver(&s, 200, &index(&[("p1", &["a", "b"])]));
        assert_eq!(gets().last().unwrap().0, s);
        assert!(kv::get("read/1").is_none());
        assert_eq!(error().as_deref(), Some(want));
    }

    // FUNCTIONAL 2.6 through the exported `following` calls; tests/following.json checks the same
    // calls without the ids.

    #[test]
    fn f_follow_either_backend() {
        reset();
        let channel = format!("watane:{}@https://c.example/#blog-based-posts", "y".repeat(52));
        let w = <Mod as Following>::follow(channel.clone()).unwrap();
        assert_eq!((w.address.as_str(), w.waiting), (channel.as_str(), true)); // F-FOLLOW-1: a channel address
        let g = <Mod as Following>::follow("https://github.com/Bob/Blog".into()).unwrap();
        assert_eq!(g.id, "github:bob/blog@main"); // F-FOLLOW-1: a GitHub address
        assert_eq!(<Mod as Following>::writers().len(), 2); // F-FOLLOW-1
        for bad in ["", "watane:short@https://c.example/#blog-based-posts", "https://gitlab.com/bob/blog", "github:bob"] {
            assert!(<Mod as Following>::follow(bad.into()).unwrap_err().starts_with("blog-based follows watane:<key>@<base>#blog-based-posts, github:"), "{bad}"); // F-FOLLOW-2
        }
        assert_eq!(<Mod as Following>::writers().len(), 2, "F-FOLLOW-2: a refused address is not followed");
    }

    #[test]
    fn f_follow_keeps_only_what_it_has_not_kept() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["one"])])), ("posts/p1/1.txt", 200, b"one".to_vec())]);
        assert_eq!(kept("p1"), (1, "T1".into()));
        let from = gets().len();
        let p = <Mod as Following>::refresh(ALICE.into()).unwrap();
        assert_eq!((p.kept, p.error), (0, None));
        serve(&[
            ("index.json", 200, index(&[("p1", &["one", "two"]), ("p2", &["new"])])),
            ("posts/p1/2.txt", 200, b"two".to_vec()),
            ("posts/p2/1.txt", 200, b"new".to_vec()),
        ]);
        // F-FOLLOW-4: the second read fetches the index and only the versions not kept yet.
        let mut fetched: Vec<String> = new_gets(from).into_iter().map(|(_, u)| u.split("/blog-based/").nth(1).unwrap().to_string()).collect();
        fetched.sort();
        assert_eq!(fetched, ["index.json", "posts/p1/2.txt", "posts/p2/1.txt"]); // F-FOLLOW-4
        assert_eq!((kept("p1"), kept("p2")), ((2, "T2".into()), (1, "T1".into()))); // F-FOLLOW-4, F-FOLLOW-5
        let f = <Mod as Following>::read(ALICE.into(), "p1".into(), Some(1)).unwrap();
        assert_eq!((f.post.text.as_str(), f.post.title.as_str()), ("one", "T1")); // F-FOLLOW-6
    }

    #[test]
    fn f_follow_a_followed_post_is_read_only() {
        follow_alice();
        <Mod as Following>::refresh(ALICE.into()).unwrap();
        serve(&[("index.json", 200, index(&[("p1", &["theirs"])])), ("posts/p1/1.txt", 200, b"theirs".to_vec())]);
        let kept = kv::imp::STATE.with(|s| s.borrow().clone());
        // The follower's own post p1 is another post: saving it leaves the followed p1 as it was.
        assert_eq!(<Mod as Posts>::write(Some("p1".into()), "mine".into()).unwrap_err(), "no post p1"); // F-FOLLOW-9
        <Mod as Posts>::write(None, "mine".into()).unwrap();
        <Mod as Posts>::write(Some("p1".into()), "mine again".into()).unwrap();
        let f = <Mod as Following>::read(ALICE.into(), "p1".into(), Some(1)).unwrap();
        assert_eq!((f.post.text.as_str(), f.post.latest), ("theirs", 1)); // F-FOLLOW-9
        kv::imp::STATE.with(|s| {
            let s = s.borrow();
            assert!(kept.iter().all(|(k, v)| s.get(k) == Some(v)), "F-FOLLOW-9: a save changed a kept key");
        });
    }
}
