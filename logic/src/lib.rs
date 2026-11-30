//! Posts and their versions in the private state of the mod (TECHNICAL 4), titles and line differences (TECHNICAL 5).
wit_bindgen::generate!({ path: "../wit", world: "blog-based", generate_all });

mod codec;
mod format;

use exports::mods::blog_based::posts::{Change, Guest, Line, Post, Summary};
use serde::{Deserialize, Serialize};
use watane::host::state;

/// Above this product of line counts the middle of a diff is not compared.
const DIFF_CAP: usize = 1_000_000;

struct Mod;

#[derive(Serialize, Deserialize)]
struct Meta {
    latest: u32,
    title: String,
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

fn get_json<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_slice(&state::get(key)?).ok()
}

fn put_json<T: Serialize>(key: &str, value: &T) {
    state::put(key, &serde_json::to_vec(value).expect("state values encode"));
}

fn ids() -> Vec<String> {
    get_json("posts").unwrap_or_default()
}

fn meta(id: &str) -> Option<Meta> {
    get_json(&format!("post/{id}"))
}

fn text(id: &str, version: u32) -> Option<String> {
    String::from_utf8(state::get(&format!("post/{id}/{version}"))?).ok()
}

fn save(id: &str, version: u32, title: &str, text: &str) {
    state::put(&format!("post/{id}/{version}"), text.as_bytes());
    put_json(&format!("post/{id}"), &Meta { latest: version, title: title.to_string() });
}

/// The first line with words in it, without its leading `#` marks; `Untitled` when none.
fn title(text: &str) -> String {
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
        assert_eq!(d("a\nb", "a\nb"), vec![s(Same, "a"), s(Same, "b")]);
        assert!(d("", "").is_empty());
    }

    #[test]
    fn ac9_one_empty_text_is_all_added_or_removed() {
        assert_eq!(d("", "a\nb"), vec![s(Added, "a"), s(Added, "b")]);
        assert_eq!(d("a\nb", ""), vec![s(Removed, "a"), s(Removed, "b")]);
    }

    #[test]
    fn ac9_insertion_keeps_surroundings_same() {
        assert_eq!(
            d("a\nb\nc\nd", "a\nb\nx\nc\nd"),
            vec![s(Same, "a"), s(Same, "b"), s(Added, "x"), s(Same, "c"), s(Same, "d")]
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
        assert_eq!(title("#\n\n  "), "Untitled");
        assert_eq!(title(""), "Untitled");
    }
}
