//! Posts and their versions in the private state of the mod (TECHNICAL 4), titles and line differences (TECHNICAL 5).
wit_bindgen::generate!({ path: "../wit", world: "blog-based", generate_all });

mod codec;
mod follow;
mod format;
mod kv;
mod publish;
#[cfg(test)]
mod recorded_site;

use exports::mods::blog_based::posts::{Change, Guest, Line, Post, Summary};
use kv::{get_json, put_json};
use serde::{Deserialize, Serialize};

/// Above this product of line counts the middle of a diff is not compared.
const DIFF_CAP: usize = 1_000_000;

struct Mod;

#[derive(Serialize, Deserialize)]
pub(crate) struct Meta {
    pub latest: u32,
    pub title: String,
}

impl Guest for Mod {
    fn list() -> Vec<Summary> {
        ids()
            .into_iter()
            .filter_map(|id| {
                let meta = meta(&id)?;
                Some(Summary { id, title: meta.title, version: meta.latest })
            })
            .collect()
    }

    fn read(id: String, version: Option<u32>) -> Result<Post, String> {
        let meta = meta(&id).ok_or_else(|| format!("no post {id}"))?;
        let version = version.unwrap_or(meta.latest);
        let text = text(&id, version).ok_or_else(|| format!("post {id} has no version {version}"))?;
        Ok(Post { id, version, latest: meta.latest, title: title(&text), text })
    }

    fn write(id: Option<String>, text: String) -> Result<Summary, String> {
        if text.trim().is_empty() {
            return Err("a post needs text".into());
        }
        let title = title(&text);
        match id {
            None => {
                let next: u64 = get_json("next").unwrap_or(1);
                let id = format!("p{next}");
                let mut all = ids();
                all.push(id.clone());
                put_json("next", &(next + 1));
                put_json("posts", &all);
                save(&id, 1, &title, &text);
                Ok(Summary { id, title, version: 1 })
            }
            Some(id) => {
                let meta = meta(&id).ok_or_else(|| format!("no post {id}"))?;
                if self::text(&id, meta.latest).as_deref() == Some(text.as_str()) {
                    return Ok(Summary { id, title: meta.title, version: meta.latest });
                }
                let version = meta.latest + 1;
                save(&id, version, &title, &text);
                Ok(Summary { id, title, version })
            }
        }
    }

    fn diff(id: String, from: u32, to: u32) -> Result<Vec<Line>, String> {
        meta(&id).ok_or_else(|| format!("no post {id}"))?;
        let get = |n: u32| text(&id, n).ok_or_else(|| format!("post {id} has no version {n}"));
        let (old, new) = (get(from)?, get(to)?);
        let old: Vec<&str> = old.lines().collect();
        let new: Vec<&str> = new.lines().collect();
        Ok(diff_lines(&old, &new)
            .into_iter()
            .map(|(change, text)| Line { change, text: text.to_string() })
            .collect())
    }
}

export!(Mod);

pub(crate) fn ids() -> Vec<String> {
    get_json("posts").unwrap_or_default()
}

pub(crate) fn meta(id: &str) -> Option<Meta> {
    get_json(&format!("post/{id}"))
}

pub(crate) fn text(id: &str, version: u32) -> Option<String> {
    String::from_utf8(kv::get(&format!("post/{id}/{version}"))?).ok()
}

fn save(id: &str, version: u32, title: &str, text: &str) {
    kv::put(&format!("post/{id}/{version}"), text.as_bytes());
    put_json(&format!("post/{id}"), &Meta { latest: version, title: title.to_string() });
}

/// The first line with words in it, without its leading `#` marks; `Untitled` when none.
pub(crate) fn title(text: &str) -> String {
    text.lines()
        .map(|l| l.trim().trim_start_matches('#').trim())
        .find(|l| !l.is_empty())
        .unwrap_or("Untitled")
        .to_string()
}

/// A line difference: common prefix and suffix are kept, the middle is matched by a longest
/// common subsequence, or, when it is too large, all removed and then all added.
fn diff_lines<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(Change, &'a str)> {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (om, nm) = (&old[prefix..old.len() - suffix], &new[prefix..new.len() - suffix]);

    let mut out: Vec<(Change, &str)> = old[..prefix].iter().map(|l| (Change::Same, *l)).collect();
    if om.len().saturating_mul(nm.len()) > DIFF_CAP {
        out.extend(om.iter().map(|l| (Change::Removed, *l)));
        out.extend(nm.iter().map(|l| (Change::Added, *l)));
    } else {
        // lcs[i][j]: length of the common subsequence of om[i..] and nm[j..].
        let w = nm.len() + 1;
        let mut lcs = vec![0u32; (om.len() + 1) * w];
        for i in (0..om.len()).rev() {
            for j in (0..nm.len()).rev() {
                lcs[i * w + j] = if om[i] == nm[j] {
                    lcs[(i + 1) * w + j + 1] + 1
                } else {
                    lcs[(i + 1) * w + j].max(lcs[i * w + j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        let mut added = Vec::new();
        while i < om.len() || j < nm.len() {
            if i < om.len() && j < nm.len() && om[i] == nm[j] {
                out.extend(added.drain(..).map(|l| (Change::Added, l)));
                out.push((Change::Same, om[i]));
                i += 1;
                j += 1;
            } else if j == nm.len() || (i < om.len() && lcs[(i + 1) * w + j] >= lcs[i * w + j + 1]) {
                out.push((Change::Removed, om[i]));
                i += 1;
            } else {
                added.push(nm[j]);
                j += 1;
            }
        }
        out.extend(added.drain(..).map(|l| (Change::Added, l)));
    }
    out.extend(old[old.len() - suffix..].iter().map(|l| (Change::Same, *l)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use Change::{Added, Removed, Same};

    fn d(old: &str, new: &str) -> Vec<(Change, String)> {
        let (o, n): (Vec<_>, Vec<_>) = (old.lines().collect(), new.lines().collect());
        diff_lines(&o, &n).into_iter().map(|(c, t)| (c, t.to_string())).collect()
    }

    fn s(c: Change, t: &str) -> (Change, String) {
        (c, t.to_string())
    }

    #[test]
    fn ac9_equal_texts_are_all_same() {
        assert_eq!(d("a\nb", "a\nb"), vec![s(Same, "a"), s(Same, "b")]); // F-VER-3
        assert!(d("", "").is_empty());
    }

    #[test]
    fn ac9_one_empty_text_is_all_added_or_removed() {
        assert_eq!(d("", "a\nb"), vec![s(Added, "a"), s(Added, "b")]); // F-VER-3
        assert_eq!(d("a\nb", ""), vec![s(Removed, "a"), s(Removed, "b")]);
    }

    #[test]
    fn ac9_insertion_keeps_surroundings_same() {
        assert_eq!(
            d("a\nb\nc\nd", "a\nb\nx\nc\nd"),
            vec![s(Same, "a"), s(Same, "b"), s(Added, "x"), s(Same, "c"), s(Same, "d")] // F-VER-3
        );
    }

    #[test]
    fn ac9_removed_before_added_within_a_change() {
        assert_eq!(
            d("a\nb\nc\nd\ne", "a\nx\nc\ny\nz\ne"),
            vec![
                s(Same, "a"),
                s(Removed, "b"),
                s(Added, "x"),
                s(Same, "c"),
                s(Removed, "d"),
                s(Added, "y"),
                s(Added, "z"),
                s(Same, "e")
            ]
        );
    }

    #[test]
    fn ac9_a_middle_over_the_cap_is_not_compared() {
        let mk = |p: &str, n: usize| -> Vec<String> {
            (0..n).map(|i| if i == n / 2 { "common".to_string() } else { format!("{p}{i}") }).collect()
        };
        let (small_o, small_n) = (mk("o", 5), mk("n", 5));
        let (o, n): (Vec<&str>, Vec<&str>) =
            (small_o.iter().map(String::as_str).collect(), small_n.iter().map(String::as_str).collect());
        assert!(diff_lines(&o, &n).contains(&(Same, "common")));
        let (big_o, big_n) = (mk("o", 1001), mk("n", 1001));
        let (o, n): (Vec<&str>, Vec<&str>) =
            (big_o.iter().map(String::as_str).collect(), big_n.iter().map(String::as_str).collect());
        let out = diff_lines(&o, &n);
        assert!(out[..1001].iter().all(|(c, _)| *c == Removed));
        assert!(out[1001..].iter().all(|(c, _)| *c == Added));
        let old: Vec<&str> = out.iter().filter(|(c, _)| *c != Added).map(|(_, t)| *t).collect();
        let new: Vec<&str> = out.iter().filter(|(c, _)| *c != Removed).map(|(_, t)| *t).collect();
        assert_eq!((old, new), (o, n));
    }

    #[test]
    fn ac10_title() {
        assert_eq!(title("# Hello\n\nFirst."), "Hello");
        assert_eq!(title("\n  \n## Deep  \nbody"), "Deep");
        assert_eq!(title("###\n# \nreal"), "real");
        assert_eq!(title("plain"), "plain");
        assert_eq!(title("#\n\n  "), "Untitled"); // F-WRITE-5
        assert_eq!(title(""), "Untitled");
    }

    // The requirements of FUNCTIONAL 2.1, 2.2 and 2.4 through the exported `posts` functions (the
    // same calls the page and an agent's tools make), over the in-memory state of kv.rs. The
    // contract files (tests/*.json) check the same calls but cannot hold the ids.
    use crate::exports::mods::blog_based::posts::Guest as Posts;
    use crate::kv::imp::{STATE, reset};

    fn w(id: Option<&str>, text: &str) -> Result<(String, String, u32), String> {
        <Mod as Posts>::write(id.map(String::from), text.into()).map(|s| (s.id, s.title, s.version))
    }
    fn r(id: &str, version: Option<u32>) -> Result<(u32, u32, String, String), String> {
        <Mod as Posts>::read(id.into(), version).map(|p| (p.version, p.latest, p.title, p.text))
    }
    fn listed() -> Vec<(String, String, u32)> {
        <Mod as Posts>::list().into_iter().map(|s| (s.id, s.title, s.version)).collect()
    }

    #[test]
    fn f_write_new_post_and_next_versions() {
        reset();
        assert_eq!(w(None, "# One\n\nfirst").unwrap(), ("p1".into(), "One".into(), 1)); // F-WRITE-1
        assert_eq!(w(None, "# Two").unwrap(), ("p2".into(), "Two".into(), 1)); // F-WRITE-1: a new id
        assert_eq!(w(Some("p1"), "# One\n\nsecond").unwrap(), ("p1".into(), "One".into(), 2)); // F-WRITE-2
        assert_eq!(w(Some("p1"), "# Uno\n\nthird").unwrap(), ("p1".into(), "Uno".into(), 3)); // F-WRITE-2
        // F-WRITE-2: every earlier version stays as it was.
        assert_eq!(r("p1", Some(1)).unwrap(), (1, 3, "One".into(), "# One\n\nfirst".into()));
        assert_eq!(r("p1", Some(2)).unwrap(), (2, 3, "One".into(), "# One\n\nsecond".into()));
        assert_eq!(r("p2", None).unwrap(), (1, 1, "Two".into(), "# Two".into()));
    }

    #[test]
    fn f_write_same_text_and_empty_text() {
        reset();
        w(None, "# A\n\nx").unwrap();
        w(Some("p1"), "# A\n\ny").unwrap();
        let before = STATE.with(|s| s.borrow().clone());
        assert_eq!(w(Some("p1"), "# A\n\ny").unwrap(), ("p1".into(), "A".into(), 2)); // F-WRITE-3
        assert_eq!(STATE.with(|s| s.borrow().clone()), before, "F-WRITE-3: no new version is kept");
        // F-WRITE-3 is about the latest only: an earlier text saved again is a new version.
        assert_eq!(w(Some("p1"), "# A\n\nx").unwrap().2, 3);
        for empty in ["", "   ", " \n\t\r\n "] {
            assert_eq!(w(None, empty).unwrap_err(), "a post needs text"); // F-WRITE-4
            assert_eq!(w(Some("p1"), empty).unwrap_err(), "a post needs text"); // F-WRITE-4
        }
        assert_eq!(listed(), [("p1".into(), "A".into(), 3)], "F-WRITE-4: a refusal keeps nothing");
    }

    #[test]
    fn f_write_titles_and_untitled() {
        reset();
        assert_eq!(w(None, "no heading mark").unwrap().1, "no heading mark"); // F-WRITE-5
        assert_eq!(w(None, "#\n\n   \n").unwrap().1, "Untitled"); // F-WRITE-5
        w(Some("p2"), "\n## Now titled \nbody").unwrap();
        assert_eq!(r("p2", Some(1)).unwrap().2, "Untitled"); // F-WRITE-5: each version its own title
        assert_eq!(r("p2", Some(2)).unwrap().2, "Now titled"); // F-WRITE-5
        assert_eq!(listed()[1], ("p2".into(), "Now titled".into(), 2)); // F-WRITE-5
    }

    #[test]
    fn f_write_ids_and_numbers_never_change_or_return() {
        reset();
        for i in 1..=12 {
            assert_eq!(w(None, &format!("post {i}")).unwrap().0, format!("p{i}")); // F-WRITE-6
        }
        for v in 2..=5 {
            assert_eq!(w(Some("p3"), &format!("post 3 v{v}")).unwrap(), ("p3".into(), format!("post 3 v{v}"), v)); // F-WRITE-6
        }
        // F-WRITE-6: refused saves give no id or number away; the next post and version follow on.
        assert!(w(None, " ").is_err() && w(Some("p99"), "x").is_err());
        assert_eq!(w(None, "next").unwrap().0, "p13"); // F-WRITE-6
        assert_eq!(w(Some("p3"), "post 3 v6").unwrap().2, 6); // F-WRITE-6
        let mut ids: Vec<String> = listed().into_iter().map(|(id, _, _)| id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 13); // F-WRITE-6: no id given twice
        assert_eq!(r("p3", Some(1)).unwrap().3, "post 3"); // F-WRITE-6: version 1 is still version 1
    }

    #[test]
    fn f_ver_list_is_in_the_order_posts_were_made() {
        reset();
        for i in 1..=11 {
            w(None, &format!("# T{:02}", 12 - i)).unwrap();
        }
        let got: Vec<String> = listed().into_iter().map(|(id, t, _)| format!("{id} {t}")).collect();
        let want: Vec<String> = (1..=11).map(|n| format!("p{n} T{:02}", 12 - n)).collect();
        assert_eq!(got, want); // F-VER-1: oldest first, not by title or by id as text
    }

    #[test]
    fn f_ver_list_read_diff_and_refusals() {
        reset();
        w(None, "# First\n").unwrap();
        w(None, "# Second\n").unwrap();
        w(Some("p1"), "# First, renamed\n").unwrap();
        w(None, "Third").unwrap();
        assert_eq!(
            listed(),
            [("p1".into(), "First, renamed".into(), 2), ("p2".into(), "Second".into(), 1), ("p3".into(), "Third".into(), 1)]
        ); // F-VER-1: the latest version's title and number

        let exact = "# Exact\r\n\r\n  trailing  \t\n\n\nlast line without end";
        w(Some("p2"), exact).unwrap();
        assert_eq!(r("p2", Some(2)).unwrap().3, exact); // F-VER-2: as saved, byte for byte
        assert_eq!(r("p2", Some(1)).unwrap().3, "# Second\n"); // F-VER-2

        let lines: Vec<(Change, String)> =
            <Mod as Posts>::diff("p1".into(), 1, 2).unwrap().into_iter().map(|l| (l.change, l.text)).collect();
        assert_eq!(lines, [s(Removed, "# First"), s(Added, "# First, renamed")]); // F-VER-3
        let back: Vec<Change> = <Mod as Posts>::diff("p1".into(), 2, 1).unwrap().into_iter().map(|l| l.change).collect();
        assert_eq!(back, [Removed, Added]); // F-VER-3: either order

        assert_eq!(r("p9", None).unwrap_err(), "no post p9"); // F-VER-4
        assert_eq!(r("p1", Some(3)).unwrap_err(), "post p1 has no version 3"); // F-VER-4
        assert_eq!(r("p1", Some(0)).unwrap_err(), "post p1 has no version 0"); // F-VER-4
        assert_eq!(<Mod as Posts>::diff("p9".into(), 1, 1).unwrap_err(), "no post p9"); // F-VER-4
        assert_eq!(<Mod as Posts>::diff("p1".into(), 1, 7).unwrap_err(), "post p1 has no version 7"); // F-VER-4
        assert_eq!(<Mod as Posts>::diff("p1".into(), 5, 1).unwrap_err(), "post p1 has no version 5"); // F-VER-4
    }

    #[test]
    fn f_keep_everything_is_in_the_host_state() {
        reset();
        w(None, "# Kept\n\none").unwrap();
        w(Some("p1"), "# Kept\n\ntwo").unwrap();
        w(None, "other").unwrap();
        let (list, p1v1, p1v2, p2) = (listed(), r("p1", Some(1)), r("p1", None), r("p2", None));
        // A restart: the host keeps its state across restarts of blog-based and of the app
        // (watane:host/state); each call starts a fresh instance, so nothing else survives.
        let kept = STATE.with(|s| s.borrow().clone());
        reset();
        assert!(listed().is_empty());
        STATE.with(|s| *s.borrow_mut() = kept);
        assert_eq!(listed(), list); // F-KEEP-1
        assert_eq!((r("p1", Some(1)), r("p1", None), r("p2", None)), (p1v1, p1v2, p2)); // F-KEEP-1
        assert_eq!(w(None, "after").unwrap().0, "p3"); // F-KEEP-1: the next id survives too
    }
}
