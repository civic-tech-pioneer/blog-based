//! Following writers through awaited, capped HTTPS reads (TECHNICAL 4.1, 5.8, 5.9).
//! Boundary B1: validate the index and each text before keeping it; never replace a kept text.
use crate::Mod;
use crate::codec::sha256_hex;
use crate::exports::mods::blog_based::following::{Followed, Guest, Progress, Writer as WitWriter};
use crate::exports::mods::blog_based::posts::{Post, Summary};
use crate::format::{self, Index, Writer};
use crate::kv::{self, get_json, put_json};
use serde::{Deserialize, Serialize};

const NAMED: usize = 10;
const CHANNEL_LATER: &str = "following a watane channel comes in a later version of blog-based";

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
                put_json(
                    &key(all.len()),
                    &WriterState {
                        name: a.clone(),
                        address: a,
                        ..Default::default()
                    },
                );
                all.len()
            }
        };
        Ok(wit_writer(k, &id))
    }

    fn writers() -> Vec<WitWriter> {
        writer_ids()
            .iter()
            .enumerate()
            .map(|(i, id)| wit_writer(i + 1, id))
            .collect()
    }

    async fn refresh(writer: String) -> Result<Progress, String> {
        let _transaction = kv::transaction();
        let k = find(&writer)?;
        let mut w = state(k);
        let repo = match format::parse_address(&w.address) {
            Ok(Writer::Github(repo)) => repo,
            _ => {
                w.error = Some(capped(CHANNEL_LATER.into()));
                put_json(&key(k), &w);
                kv::commit()?;
                return Ok(Progress {
                    kept: 0,
                    remaining: 0,
                    error: w.error,
                });
            }
        };
        let index_url = format::raw_url(&repo, "index.json");
        let index = match kv::http_get(&index_url).await {
            Ok((404, _)) => Err(format!(
                "{}: no blog-based/index.json on branch {} (is the repository public and pushed?)",
                w.address, repo.branch
            )),
            Ok((200, body)) => format::read_index(&w.address, &body),
            Ok((status, _)) => Err(format!("{}: status {status}", w.address)),
            Err(e) if e == "above 1 MiB" => {
                Err(format!("{}: index.json is above 1 MiB", w.address))
            }
            Err(e) => Err(format!("{}: {e}", w.address)),
        };
        let index = match index {
            Ok(index) => index,
            Err(e) => {
                w.error = Some(capped(e));
                put_json(&key(k), &w);
                kv::commit()?;
                return Ok(Progress {
                    kept: 0,
                    remaining: remaining(k),
                    error: w.error,
                });
            }
        };
        w.name = index.name.clone();
        w.error = None;
        let mut wanted = Vec::new();
        for p in &index.posts {
            for v in &p.versions {
                let base = format!("{}/{}/{}", key(k), p.id, v.version);
                match kv::get(&format!("{base}/sha256")) {
                    Some(kept) if kept != v.sha256.as_bytes() => {
                        let c = (p.id.clone(), v.version);
                        if !w.changed.contains(&c) {
                            w.changed.push(c);
                        }
                    }
                    Some(_) => {}
                    None => {
                        wanted.push((p.id.clone(), v.version, v.sha256.clone(), v.title.clone()))
                    }
                }
            }
        }
        let json = format::write_index(&index);
        if kv::get(&index_key(k)).as_deref() != Some(json.as_slice()) {
            kv::put(&index_key(k), &json);
        }
        put_json(&key(k), &w);
        kv::commit()?;
        let mut kept = 0;
        let mut skipped = Vec::new();
        for (id, version, hash, title) in wanted {
            let url = format::raw_url(&repo, &format!("posts/{id}/{version}.txt"));
            let result = match kv::http_get(&url).await {
                Ok((200, body)) if sha256_hex(&body) != hash => {
                    Err("does not match its index".to_string())
                }
                Ok((200, body)) => {
                    String::from_utf8(body).map_err(|_| "is not UTF-8 text".to_string())
                }
                Ok((status, _)) => Err(format!("status {status}")),
                Err(e) => Err(e),
            };
            match result {
                Ok(text) => {
                    if keep(k, &id, version, &hash, &title, &text) {
                        kept += 1;
                        kv::commit()?;
                    }
                }
                Err(e) => skipped.push(format!("{id} version {version} {e}")),
            }
        }
        w = state(k);
        w.error = skipped_error(&w.address, &skipped).map(capped);
        put_json(&key(k), &w);
        kv::commit()?;
        Ok(Progress {
            kept,
            remaining: remaining(k),
            error: w.error,
        })
    }

    fn read(writer: String, id: String, version: Option<u32>) -> Result<Followed, String> {
        let k = find(&writer)?;
        let w = state(k);
        let post = w
            .posts
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("{writer} has no post {id}"))?;
        let n = version.unwrap_or(post.latest);
        let text = kv::get(&format!("{}/{id}/{n}", key(k)))
            .and_then(|b| String::from_utf8(b).ok())
            .ok_or_else(|| format!("{writer}'s post {id} has no version {n}"))?;
        let title: String = get_json(&format!("{}/{id}/{n}/title", key(k))).unwrap_or_default();
        Ok(Followed {
            post: Post {
                id: id.clone(),
                version: n,
                latest: post.latest,
                title,
                text,
            },
            changed: w.changed.contains(&(id, n)),
        })
    }
}

fn keep(k: usize, id: &str, version: u32, hash: &str, title: &str, text: &str) -> bool {
    let base = format!("{}/{id}/{version}", key(k));
    if kv::get(&base).is_some() {
        return false;
    }
    kv::put(&base, text.as_bytes());
    kv::put(&format!("{base}/sha256"), hash.as_bytes());
    put_json(&format!("{base}/title"), &title);
    let mut w = state(k);
    match w.posts.iter_mut().find(|p| p.id == id) {
        Some(p) if p.latest >= version => {}
        Some(p) => {
            p.latest = version;
            p.title = title.into();
        }
        None => w.posts.push(KeptPost {
            id: id.into(),
            latest: version,
            title: title.into(),
        }),
    }
    put_json(&key(k), &w);
    true
}

const ERROR_CHARS: usize = 300;
fn capped(e: String) -> String {
    let e = format::shown(&e);
    match e.char_indices().nth(ERROR_CHARS - 1) {
        Some((at, _)) if e.chars().count() > ERROR_CHARS => format!("{}…", &e[..at]),
        _ => e,
    }
}
fn skipped_error(address: &str, skipped: &[String]) -> Option<String> {
    if skipped.is_empty() {
        return None;
    }
    let mut e = format!(
        "{address}: {}",
        skipped
            .iter()
            .take(NAMED)
            .cloned()
            .collect::<Vec<_>>()
            .join("; ")
    );
    if skipped.len() > NAMED {
        e.push_str(&format!("; and {} more", skipped.len() - NAMED));
    }
    Some(e)
}
fn remaining(k: usize) -> u32 {
    let Some(index) = kv::get(&index_key(k)).and_then(|b| serde_json::from_slice::<Index>(&b).ok())
    else {
        return 0;
    };
    index
        .posts
        .iter()
        .flat_map(|p| p.versions.iter().map(move |v| (p, v)))
        .filter(|(p, v)| kv::get(&format!("{}/{}/{}", key(k), p.id, v.version)).is_none())
        .count() as u32
}
fn writer_ids() -> Vec<String> {
    get_json("writers").unwrap_or_default()
}
fn find(writer: &str) -> Result<usize, String> {
    writer_ids()
        .iter()
        .position(|w| w == writer)
        .map(|i| i + 1)
        .ok_or_else(|| format!("not following {writer}"))
}
fn state(k: usize) -> WriterState {
    get_json(&key(k)).unwrap_or_default()
}
fn wit_writer(k: usize, id: &str) -> WitWriter {
    let w = state(k);
    WitWriter {
        id: id.into(),
        waiting: id.starts_with("watane:") && w.posts.is_empty(),
        posts: w
            .posts
            .iter()
            .map(|p| Summary {
                id: p.id.clone(),
                title: p.title.clone(),
                version: p.latest,
            })
            .collect(),
        address: w.address,
        name: w.name,
        error: w.error.map(capped),
    }
}
fn key(k: usize) -> String {
    format!("writer/{k}")
}
fn index_key(k: usize) -> String {
    format!("writer/{k}/index")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exports::mods::blog_based::following::Guest as Following;
    use crate::format::{IndexPost, Version};
    use crate::kv::imp::{GETS, reply, reset};
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    fn ready<T>(f: impl Future<Output = T>) -> T {
        let mut f = std::pin::pin!(f);
        let mut cx = Context::from_waker(Waker::noop());
        match f.as_mut().poll(&mut cx) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("test fake should be ready"),
        }
    }
    const ALICE: &str = "github:alice/notes@main";
    fn follow() {
        reset();
        <Mod as Following>::follow(ALICE.into()).unwrap();
    }
    fn url(path: &str) -> String {
        format!("https://raw.githubusercontent.com/alice/notes/main/blog-based/{path}")
    }
    fn index(texts: &[&str]) -> Vec<u8> {
        format::write_index(&Index {
            format: 1,
            writer: ALICE.into(),
            name: "Alice".into(),
            posts: vec![IndexPost {
                id: "p1".into(),
                versions: texts
                    .iter()
                    .enumerate()
                    .map(|(i, t)| Version {
                        version: i as u32 + 1,
                        title: format!("T{}", i + 1),
                        sha256: sha256_hex(t.as_bytes()),
                    })
                    .collect(),
            }],
        })
    }
    fn refresh() -> Progress {
        ready(<Mod as Following>::refresh(ALICE.into())).unwrap()
    }

    #[test]
    fn ac_follow_once_without_network() {
        follow();
        let again = <Mod as Following>::follow("https://github.com/Alice/Notes".into()).unwrap();
        assert_eq!(again.id, ALICE); // F-FOLLOW-1
        assert_eq!(<Mod as Following>::writers().len(), 1); // F-FOLLOW-1
        assert!(GETS.with(|g| g.borrow().is_empty()));
    }

    #[test]
    fn ac1_awaited_refresh_keeps_versions_and_skips_duplicates() {
        follow();
        reply(&url("index.json"), Ok((200, index(&["one", "two"]))));
        reply(&url("posts/p1/1.txt"), Ok((200, b"one".to_vec())));
        reply(&url("posts/p1/2.txt"), Ok((200, b"two".to_vec())));
        let p = refresh();
        assert_eq!((p.kept, p.remaining, p.error), (2, 0, None)); // F-FOLLOW-4
        assert_eq!(<Mod as Following>::writers()[0].posts[0].version, 2); // F-FOLLOW-5
        assert_eq!(
            <Mod as Following>::read(ALICE.into(), "p1".into(), Some(1))
                .unwrap()
                .post
                .text,
            "one"
        ); // F-FOLLOW-6
        assert_eq!(refresh().kept, 0); // F-FOLLOW-4
        assert_eq!(GETS.with(|g| g.borrow().len()), 4, "texts read once");
    }

    #[test]
    fn ac2_changed_hash_keeps_first_text() {
        follow();
        reply(&url("index.json"), Ok((200, index(&["one"]))));
        reply(&url("posts/p1/1.txt"), Ok((200, b"one".to_vec())));
        refresh();
        reply(&url("index.json"), Ok((200, index(&["changed", "two"]))));
        reply(&url("posts/p1/2.txt"), Ok((200, b"two".to_vec())));
        assert_eq!(refresh().kept, 1);
        let f = <Mod as Following>::read(ALICE.into(), "p1".into(), Some(1)).unwrap();
        assert_eq!((f.post.text.as_str(), f.changed), ("one", true)); // F-FOLLOW-7
    }

    #[test]
    fn ac3_failed_reads_keep_prior_text_and_retry() {
        follow();
        reply(&url("index.json"), Ok((200, index(&["one", "two"]))));
        reply(&url("posts/p1/1.txt"), Ok((200, b"one".to_vec())));
        reply(&url("posts/p1/2.txt"), Err("the read failed: TLS".into()));
        let p = refresh();
        assert_eq!((p.kept, p.remaining), (1, 1)); // F-FOLLOW-8
        assert!(p.error.unwrap().contains("TLS"));
        reply(&url("posts/p1/2.txt"), Ok((200, b"two".to_vec())));
        assert_eq!((refresh().kept, refresh().remaining), (1, 0)); // F-KEEP-1
        reply(&url("index.json"), Ok((404, vec![])));
        assert!(
            refresh()
                .error
                .unwrap()
                .contains("no blog-based/index.json")
        ); // F-FOLLOW-8
        assert_eq!(
            <Mod as Following>::read(ALICE.into(), "p1".into(), Some(1))
                .unwrap()
                .post
                .text,
            "one"
        );
        assert_eq!(kv::get("writer/1/p1/1").as_deref(), Some(b"one".as_slice())); // F-FOLLOW-9: reading did not change the writer's text
    }

    #[test]
    fn ac3_status_hash_and_caps_keep_valid_versions() {
        follow();
        reply(&url("index.json"), Ok((500, vec![])));
        assert_eq!(
            refresh().error.as_deref(),
            Some("github:alice/notes@main: status 500")
        ); // F-FOLLOW-8
        reply(&url("index.json"), Ok((200, vec![b'x'; kv::MAX_BYTES + 1])));
        assert_eq!(
            refresh().error.as_deref(),
            Some("github:alice/notes@main: index.json is above 1 MiB")
        ); // F-FOLLOW-8
        reply(&url("index.json"), Ok((200, index(&["one", "two"]))));
        reply(&url("posts/p1/1.txt"), Ok((200, b"tampered".to_vec())));
        reply(
            &url("posts/p1/2.txt"),
            Ok((200, vec![b'x'; kv::MAX_BYTES + 1])),
        );
        let p = refresh();
        assert_eq!((p.kept, p.remaining), (0, 2));
        let error = p.error.unwrap();
        assert!(
            error.contains("p1 version 1 does not match its index")
                && error.contains("p1 version 2 above 1 MiB")
        ); // F-FOLLOW-8
        reply(&url("posts/p1/1.txt"), Ok((200, b"one".to_vec())));
        reply(&url("posts/p1/2.txt"), Ok((200, b"two".to_vec())));
        assert_eq!(refresh().kept, 2); // F-FOLLOW-4
        assert_eq!(
            ready(kv::http_get("https://example.com/x")).unwrap_err(),
            "the address is not allowed"
        ); // F-FOLLOW-2
    }

    #[test]
    fn hostile_index_error_is_capped_and_sanitized() {
        follow();
        reply(
            &url("index.json"),
            Ok((
                200,
                format!("{{\"format\":\"{}\"}}", "\u{202e}é".repeat(100_000)).into_bytes(),
            )),
        );
        let e = refresh().error.unwrap();
        assert!(e.chars().count() <= 300 && !e.contains('\u{202e}') && !e.contains("éé"));
    }

    #[test]
    fn error_limits_and_old_error_are_safe() {
        let e = capped(format!("{}\u{202e}\n\u{200b}", "x".repeat(400)));
        assert_eq!(e.chars().count(), 300);
        assert!(e.ends_with('…'));
        assert!(!e.contains('\n'));
        assert!(!e.contains('\u{202e}'));
        assert!(!e.contains('\u{200b}'));
        follow();
        let mut w = state(1);
        w.error = Some("old\u{202e}\n".into());
        put_json(&key(1), &w);
        assert_eq!(
            <Mod as Following>::writers()[0].error.as_deref(),
            Some("old��")
        );
        let skipped = (1..=12)
            .map(|i| format!("p{i} version 1 failed"))
            .collect::<Vec<_>>();
        let e = skipped_error(ALICE, &skipped).unwrap();
        assert!(e.contains("p10 version 1 failed; and 2 more"));
        assert!(!e.contains("p11 version"));
    }

    #[test]
    fn newest_kept_version_and_non_utf8_skip() {
        follow();
        assert!(<Mod as Following>::read(ALICE.into(), "p1".into(), None).is_err());
        assert!(keep(1, "p1", 2, "hash2", "Second", "two"));
        assert!(keep(1, "p1", 1, "hash1", "First", "one"));
        let latest = <Mod as Following>::read(ALICE.into(), "p1".into(), None).unwrap();
        assert_eq!((latest.post.version, latest.post.text.as_str()), (2, "two"));
        let mut i: Index = serde_json::from_slice(&index(&["one", "two", "three"])).unwrap();
        i.posts[0].versions[2].sha256 = sha256_hex(&[0xff]);
        reply(&url("index.json"), Ok((200, format::write_index(&i))));
        reply(&url("posts/p1/3.txt"), Ok((200, vec![0xff])));
        let p = refresh();
        assert_eq!((p.kept, p.remaining), (0, 1));
        assert!(p.error.unwrap().contains("is not UTF-8 text"));
    }

    #[test]
    fn ac1_index_committed_before_first_text_await() {
        follow();
        let mut old = state(1);
        old.error = Some("old read failed".into());
        put_json(&key(1), &old);
        reply(&url("index.json"), Ok((200, index(&["one"]))));
        crate::kv::imp::hold(&url("posts/p1/1.txt"));
        let mut future = Box::pin(<Mod as Following>::refresh(ALICE.into()));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(matches!(future.as_mut().poll(&mut cx), Poll::Pending));
        crate::kv::imp::STATE.with(|s| {
            let committed = s.borrow();
            assert!(committed.contains_key("writer/1/index")); // F-FOLLOW-4, F-KEEP-1
            let w: WriterState = serde_json::from_slice(&committed["writer/1"]).unwrap();
            assert_eq!(w.error, None);
        });
        drop(future);
    }

    #[test]
    fn interrupted_read_keeps_commits_and_retry() {
        follow();
        let mut old = state(1);
        old.error = Some("old read failed".into());
        put_json(&key(1), &old);
        reply(&url("index.json"), Ok((200, index(&["one", "two"]))));
        reply(&url("posts/p1/1.txt"), Ok((200, b"one".to_vec())));
        crate::kv::imp::hold(&url("posts/p1/2.txt"));
        let mut future = Box::pin(<Mod as Following>::refresh(ALICE.into()));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(matches!(future.as_mut().poll(&mut cx), Poll::Pending));
        assert!(
            crate::kv::imp::STATE.with(|s| s.borrow().contains_key("writer/1/index")),
            "accepted index must be committed before a text read can wait"
        ); // F-FOLLOW-4, F-KEEP-1
        assert_eq!(kv::get("writer/1/p1/1").as_deref(), Some(b"one".as_slice()));
        assert!(kv::get("writer/1/index").is_some());
        assert_eq!(
            state(1).error,
            None,
            "accepted index clears stale error before the next await"
        );
        assert!(kv::get("writer/1/p1/2").is_none());
        drop(future);
        crate::kv::imp::unhold(&url("posts/p1/2.txt"));
        reply(&url("posts/p1/2.txt"), Ok((200, b"two".to_vec())));
        let p = refresh();
        assert_eq!((p.kept, p.remaining, p.error), (1, 0, None));
    }

    #[test]
    fn retry_clears_error_and_changed_is_unique() {
        follow();
        reply(&url("index.json"), Ok((500, vec![])));
        assert!(refresh().error.is_some());
        reply(&url("index.json"), Ok((200, index(&["one"]))));
        reply(
            &url("posts/p1/1.txt"),
            Err("temporarily unavailable".into()),
        );
        assert_eq!(refresh().remaining, 1);
        assert!(
            state(1)
                .error
                .as_ref()
                .unwrap()
                .contains("temporarily unavailable")
        );
        reply(&url("posts/p1/1.txt"), Ok((200, b"one".to_vec())));
        assert_eq!(refresh().error, None);
        reply(&url("index.json"), Ok((200, index(&["changed"]))));
        refresh();
        refresh();
        assert_eq!(state(1).changed, vec![("p1".into(), 1)]);
    }
}
