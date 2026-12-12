//! The published format and addresses (TECHNICAL 4.2).

use serde::{Deserialize, Serialize};

pub(crate) const MAX_BYTES: usize = 1 << 20;
pub(crate) const MAX_POSTS: usize = 10_000;
const SUFFIX: &str = "#blog-based-posts";
const Z32: &str = "ybndrfg8ejkmcpqxot1uwisza345h769";
const NOT_AN_ADDRESS: &str = "blog-based follows watane:<key>@<base>#blog-based-posts, github:<owner>/<repo>[@<branch>] or https://github.com/<owner>/<repo>";

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Repo {
    pub owner: String,
    pub repo: String,
    pub branch: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Writer {
    Github(Repo),
    Channel { key: String, link: String },
}

impl Writer {
    pub fn id(&self) -> String {
        match self {
            Writer::Github(r) => format!(
                "github:{}/{}@{}",
                r.owner.to_lowercase(),
                r.repo.to_lowercase(),
                r.branch
            ),
            Writer::Channel { key, .. } => format!("watane:{key}"),
        }
    }

    pub fn address(&self) -> String {
        match self {
            Writer::Github(r) => format!("github:{}/{}@{}", r.owner, r.repo, r.branch),
            Writer::Channel { link, .. } => format!("{link}{SUFFIX}"),
        }
    }
}

fn owner_rule(s: &str) -> Result<(), &'static str> {
    if s.is_empty() || s.len() > 39 || !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("the owner needs 1 to 39 letters, digits or -");
    }
    if s.starts_with('-') || s.ends_with('-') {
        return Err("the owner does not start or end with -");
    }
    Ok(())
}

fn repo_rule(s: &str) -> Result<(), &'static str> {
    if s.is_empty()
        || s.len() > 100
        || !s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    {
        return Err("the repository needs 1 to 100 letters, digits, -, _ or .");
    }
    if s == "." || s == ".." {
        return Err("the repository is not . or ..");
    }
    Ok(())
}

fn branch_rule(s: &str) -> Result<(), &'static str> {
    if s.is_empty()
        || s.len() > 100
        || !s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c))
    {
        return Err("the branch needs 1 to 100 letters, digits, -, _, . or /");
    }
    if s.contains("..") || s.contains("//") || s.starts_with('/') || s.ends_with('/') {
        return Err("the branch has no .., // or / at an end");
    }
    Ok(())
}

pub(crate) fn check_repository(r: &Repo) -> Result<(), String> {
    owner_rule(&r.owner)
        .and_then(|_| repo_rule(&r.repo))
        .and_then(|_| branch_rule(&r.branch))
        .map_err(|why| format!("not a GitHub repository: {why}"))
}

/// Checks a channel link without its `#` part; answers the key.
pub(crate) fn check_channel_link(link: &str) -> Result<String, String> {
    let bad = |why: &str| Err(format!("not a channel link: {why}"));
    let Some(rest) = link.strip_prefix("watane:") else {
        return bad("it starts with watane:");
    };
    let Some((key, base)) = rest.split_once('@') else {
        return bad("it is watane:<key>@<base>");
    };
    if key.chars().count() != 52 || !key.chars().all(|c| Z32.contains(c)) {
        return bad("the key is 52 z-base-32 characters");
    }
    let Some(after) = base.strip_prefix("https://") else {
        return bad("the base starts with https://");
    };
    if base.chars().any(char::is_whitespace) {
        return bad("the base has no whitespace");
    }
    let host = after.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() {
        return bad("the base has a host");
    }
    Ok(key.to_string())
}

pub(crate) fn parse_address(s: &str) -> Result<Writer, String> {
    let refuse = || NOT_AN_ADDRESS.to_string();
    let repo = |owner: &str, name: &str, branch: &str| {
        let r = Repo { owner: owner.into(), repo: name.into(), branch: branch.into() };
        check_repository(&r).map(|_| Writer::Github(r)).map_err(|_| refuse())
    };
    if let Some(rest) = s.strip_prefix("github:") {
        let (path, branch) = rest.split_once('@').unwrap_or((rest, "main"));
        let (owner, name) = path.split_once('/').ok_or_else(refuse)?;
        return repo(owner, name, branch);
    }
    if let Some(rest) = s.strip_prefix("https://github.com/") {
        let rest = rest.strip_suffix('/').unwrap_or(rest);
        let (owner, name) = rest.split_once('/').ok_or_else(refuse)?;
        return repo(owner, name, "main");
    }
    if let Some(link) = s.strip_suffix(SUFFIX) {
        let key = check_channel_link(link).map_err(|_| refuse())?;
        return Ok(Writer::Channel { key, link: link.to_string() });
    }
    Err(refuse())
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub(crate) struct Version {
    pub version: u32,
    pub title: String,
    pub sha256: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub(crate) struct IndexPost {
    pub id: String,
    pub versions: Vec<Version>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub(crate) struct Index {
    pub format: u32,
    pub writer: String,
    pub name: String,
    pub posts: Vec<IndexPost>,
}

pub(crate) fn write_index(index: &Index) -> Vec<u8> {
    serde_json::to_vec(index).expect("an index is serializable")
}

/// `p` and a u32 from 1 without leading zeros.
pub(crate) fn check_id(id: &str) -> bool {
    match id.strip_prefix('p') {
        Some(n) if !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit()) => {
            n.parse::<u32>().is_ok()
        }
        _ => false,
    }
}

/// A character watane's text rules refuse: a control or a direction character.
fn refused(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

pub(crate) fn text_rule(value: &str, max: usize) -> Result<(), &'static str> {
    let count = value.chars().count();
    if count < 1 || count > max {
        return Err("invalid character count");
    }
    if value.chars().any(refused) {
        return Err("control or direction character refused");
    }
    if value.starts_with(char::is_whitespace) || value.ends_with(char::is_whitespace) {
        return Err("leading or trailing whitespace refused");
    }
    Ok(())
}

/// Text to show that may hold what others wrote (a host's or a stream's message): each character
/// that `text_rule` refuses, and each line or paragraph separator, zero-width space or byte order mark,
/// becomes U+FFFD, and the ends are trimmed (S231, #32; review S231 A1.3).
pub(crate) fn shown(text: &str) -> String {
    let hidden = |c| refused(c) || matches!(c, '\u{2028}' | '\u{2029}' | '\u{200B}' | '\u{FEFF}');
    text.chars().map(|c| if hidden(c) { '\u{FFFD}' } else { c }).collect::<String>().trim().to_string()
}

/// A serde message without the string value it may quote (`invalid type: string "…", expected
/// …`), so an index cannot put its own text into its writer's error (S231, #32).
fn unquoted(e: &serde_json::Error) -> String {
    let msg = e.to_string();
    for kind in ["invalid type", "invalid value"] {
        if let Some(rest) = msg.strip_prefix(&format!("{kind}: string \"")) {
            if let Some(at) = rest.rfind("\", expected ") {
                return format!("{kind}: a string, expected {}", &rest[at + 12..]);
            }
        }
    }
    if msg.contains('"') {
        return "it does not have the published shape".into();
    }
    msg
}

pub(crate) fn read_index(writer: &str, json: &[u8]) -> Result<Index, String> {
    let fail = |what: String| Err(format!("{writer}: {what}"));
    if json.len() > MAX_BYTES {
        return fail("index.json is above 1 MiB".into());
    }
    let value: serde_json::Value = match serde_json::from_slice(json) {
        Ok(v) => v,
        Err(e) => return fail(format!("index.json is not valid: {}", unquoted(&e))),
    };
    match value.get("format") {
        Some(n) if !n.is_number() => return fail("index.json is not valid: format is not a number".into()),
        Some(n) if n.as_u64() != Some(1) => return Err(format!("{writer} publishes format {n}")),
        _ => {}
    }
    let index: Index = match serde_json::from_value(value) {
        Ok(i) => i,
        Err(e) => return fail(format!("index.json is not valid: {}", unquoted(&e))),
    };
    if index.posts.len() > MAX_POSTS {
        return fail("more than 10 000 posts".into());
    }
    if let Err(rule) = text_rule(&index.name, 64) {
        return fail(format!("the name breaks watane's text rules: {rule}"));
    }
    let mut seen = std::collections::BTreeSet::new();
    for (i, post) in index.posts.iter().enumerate() {
        let id = &post.id;
        if !check_id(id) {
            // Named by its place: the id is the index's own text (S231, #32).
            return fail(format!("post {} of index.json has a bad id", i + 1));
        }
        if !seen.insert(id.as_str()) {
            return fail(format!("post {id} appears twice"));
        }
        if post.versions.iter().enumerate().any(|(i, v)| v.version as usize != i + 1) {
            return fail(format!("post {id} versions are not 1 to n"));
        }
        for v in &post.versions {
            let n = v.version;
            if v.sha256.len() != 64 || !v.sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
                return fail(format!("bad sha256 for {id} version {n}"));
            }
            if let Err(rule) = text_rule(&v.title, 280) {
                return fail(format!("the title of {id} version {n} breaks watane's text rules: {rule}"));
            }
        }
    }
    Ok(index)
}

/// The URL of a file under `blog-based/` of the repository, e.g. `index.json` or `posts/p1/1.txt`.
pub(crate) fn raw_url(repo: &Repo, path: &str) -> String {
    format!(
        "https://raw.githubusercontent.com/{}/{}/{}/blog-based/{path}",
        repo.owner, repo.repo, repo.branch
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "ybndrfg8ejkmcpqxot1uwisza345h769ybndrfg8ejkmcpqxot1u";
    const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn repo(o: &str, r: &str, b: &str) -> Repo {
        Repo { owner: o.into(), repo: r.into(), branch: b.into() }
    }

    #[test]
    fn ac1_parse_accepts() {
        let w = parse_address("github:O/R").unwrap();
        assert_eq!(w, Writer::Github(repo("O", "R", "main")));
        assert_eq!(w.id(), "github:o/r@main");
        assert_eq!(w.address(), "github:O/R@main");
        assert_eq!(parse_address("github:O/R@b/x").unwrap().id(), "github:o/r@b/x");
        assert_eq!(parse_address("https://github.com/o/r").unwrap().id(), "github:o/r@main");
        assert_eq!(parse_address("https://github.com/o/r/").unwrap().id(), "github:o/r@main");
        let link = format!("watane:{KEY}@https://x.example/p");
        let w = parse_address(&format!("{link}#blog-based-posts")).unwrap();
        assert_eq!(w.id(), format!("watane:{KEY}"));
        assert_eq!(w.address(), format!("{link}#blog-based-posts"));
    }

    #[test]
    fn ac1_parse_refuses() {
        let link = format!("watane:{KEY}@https://x.example");
        for s in [
            "github:-o/r", "github:o-/r", "github:o/.", "github:o/..", "github:o/r@a..b",
            "github:o/r@a//b", "github:o/r@a/", "github:o/r@/a", "github:o", "github:o/r/x",
            "https://github.com/o", "https://github.com/o/r/x", "hello", "",
            &link, &format!("{link}#other"),
        ] {
            let e = parse_address(s).unwrap_err();
            assert!(e.starts_with("blog-based follows watane:<key>@<base>#blog-based-posts"), "{s}");
        }
    }

    #[test]
    fn ac2_checks() {
        assert!(check_repository(&repo("o", "r", "main")).is_ok());
        let e = check_repository(&repo("o", "..", "main")).unwrap_err();
        assert!(e.starts_with("not a GitHub repository: "));
        assert_eq!(check_channel_link(&format!("watane:{KEY}@https://h/p")).unwrap(), KEY);
        for l in [
            format!("watane:{KEY}@http://h"), format!("watane:{KEY}@https://"),
            format!("watane:{KEY}@https:///p"), format!("watane:{KEY}@https://h /p"),
            format!("watane:{}@https://h", &KEY[1..]), "watane:x".into(), "other".into(),
            format!("watane:{}l@https://h", &KEY[1..]),
        ] {
            assert!(check_channel_link(&l).unwrap_err().starts_with("not a channel link: "), "{l}");
        }
    }

    fn index() -> Index {
        Index {
            format: 1,
            writer: "github:o/r@main".into(),
            name: "Alice".into(),
            posts: vec![IndexPost {
                id: "p2".into(),
                versions: vec![
                    Version { version: 1, title: "One".into(), sha256: SHA.into() },
                    Version { version: 2, title: "Two".into(), sha256: SHA.into() },
                ],
            }, IndexPost { id: "p1".into(), versions: vec![] }],
        }
    }

    #[test]
    fn ac4_round_trip() {
        let i = index();
        let bytes = write_index(&i);
        assert_eq!(bytes, write_index(&i));
        assert_eq!(read_index("w", &bytes).unwrap(), i);
    }

    fn read_with(f: impl FnOnce(&mut serde_json::Value)) -> String {
        let mut v: serde_json::Value = serde_json::from_slice(&write_index(&index())).unwrap();
        f(&mut v);
        read_index("w", v.to_string().as_bytes()).unwrap_err()
    }

    #[test]
    fn ac3_refusals() {
        assert_eq!(read_with(|v| v["format"] = 2.into()), "w publishes format 2");
        assert_eq!(read_with(|v| v["format"] = "2".into()), "w: index.json is not valid: format is not a number");
        assert_eq!(read_with(|v| v["posts"][1]["id"] = "x".into()), "w: post 2 of index.json has a bad id");
        let e = read_with(|v| v["posts"][0]["versions"][0]["version"] = "evil\u{202E}".into());
        assert_eq!(e, "w: index.json is not valid: invalid type: a string, expected u32");
        for id in ["p0", "p01", "p4294967296", "x1", "p", "p-1"] {
            assert_eq!(read_with(|v| v["posts"][0]["id"] = id.into()), "w: post 1 of index.json has a bad id", "{id}");
        }
        assert_eq!(read_with(|v| v["posts"][0]["versions"][1]["version"] = 3.into()), "w: post p2 versions are not 1 to n");
        assert_eq!(read_with(|v| v["posts"][0]["versions"][0]["sha256"] = "ABC".into()), "w: bad sha256 for p2 version 1");
        assert_eq!(read_with(|v| v["name"] = "".into()), "w: the name breaks watane's text rules: invalid character count");
        assert_eq!(read_with(|v| v["name"] = "a".repeat(65).into()), "w: the name breaks watane's text rules: invalid character count");
        assert_eq!(
            read_with(|v| v["posts"][0]["versions"][1]["title"] = " x".into()),
            "w: the title of p2 version 2 breaks watane's text rules: leading or trailing whitespace refused"
        );
        assert!(read_with(|v| v["posts"][0]["versions"][1]["title"] = "a".repeat(281).into()).contains("count"));
        assert_eq!(read_index("w", &vec![b' '; MAX_BYTES + 1]).unwrap_err(), "w: index.json is above 1 MiB");
        assert!(read_index("w", b"{").unwrap_err().starts_with("w: index.json is not valid: "));
        let many = serde_json::json!({"format":1,"writer":"x","name":"n",
            "posts": (1..=MAX_POSTS + 1).map(|i| serde_json::json!({"id": format!("p{i}"), "versions": []})).collect::<Vec<_>>()});
        assert_eq!(read_index("w", many.to_string().as_bytes()).unwrap_err(), "w: more than 10 000 posts");
    }

    #[test]
    fn ac3_a_post_twice_is_refused() {
        let mut v: serde_json::Value = serde_json::from_slice(&write_index(&Index {
            format: 1,
            writer: "w".into(),
            name: "n".into(),
            posts: vec![IndexPost { id: "p1".into(), versions: vec![] }],
        }))
        .unwrap();
        let p = v["posts"][0].clone();
        v["posts"].as_array_mut().unwrap().push(p);
        assert_eq!(read_index("w", &serde_json::to_vec(&v).unwrap()).unwrap_err(), "w: post p1 appears twice");
    }

    #[test]
    fn ac3_unknown_fields_ignored() {
        let mut v: serde_json::Value = serde_json::from_slice(&write_index(&index())).unwrap();
        v["extra"] = 1.into();
        v["posts"][0]["more"] = "x".into();
        assert_eq!(read_index("w", v.to_string().as_bytes()).unwrap(), index());
    }

    #[test]
    fn ac6_text_rule() {
        assert!(text_rule("a", 1).is_ok());
        assert_eq!(text_rule("", 5), Err("invalid character count"));
        assert_eq!(text_rule("abcdef", 5), Err("invalid character count"));
        assert!(text_rule("ääääß", 5).is_ok());
        for c in ['\n', '\u{0}', '\u{61C}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{202E}', '\u{2066}', '\u{2069}'] {
            assert_eq!(text_rule(&format!("a{c}b"), 9), Err("control or direction character refused"), "{c:?}");
        }
        assert!(text_rule("a\u{202F}b", 9).is_ok());
        assert_eq!(text_rule(" a", 9), Err("leading or trailing whitespace refused"));
        assert_eq!(text_rule("a\u{3000}", 9), Err("leading or trailing whitespace refused"));
    }

    #[test]
    fn ac3_shown_replaces_what_text_rule_refuses() {
        assert_eq!(shown("a\nb\u{202E}c"), "a\u{FFFD}b\u{FFFD}c");
        assert_eq!(shown("  a\u{202F}b "), "a\u{202F}b");
        assert_eq!(shown("\u{0}"), "\u{FFFD}");
        // Review S231 A1.3: separators and invisible marks are not shown either.
        assert_eq!(shown("a\u{2028}b\u{2029}c\u{200B}d\u{FEFF}e"), "a\u{FFFD}b\u{FFFD}c\u{FFFD}d\u{FFFD}e");
    }

    #[test]
    fn ac5_raw_url() {
        assert_eq!(
            raw_url(&repo("O", "r", "a/b"), "index.json"),
            "https://raw.githubusercontent.com/O/r/a/b/blog-based/index.json"
        );
    }

    #[test]
    fn p1_1_rule_bounds() {
        let ok = |o: &str, r: &str, b: &str| check_repository(&repo(o, r, b)).is_ok();
        let (a39, a40, a100, a101) = ("a".repeat(39), "a".repeat(40), "a".repeat(100), "a".repeat(101));
        assert!(ok(&a39, "r", "main") && !ok(&a40, "r", "main"));
        assert!(ok("o", &a100, "main") && !ok("o", &a101, "main"));
        assert!(ok("o", "r", &a100) && !ok("o", "r", &a101));
        assert_eq!(read_with(|v| v["posts"][0]["versions"][0]["sha256"] = SHA.to_uppercase().into()), "w: bad sha256 for p2 version 1");
        let posts = |n: usize| (1..=n).map(|i| serde_json::json!({"id": format!("p{i}"), "versions": []})).collect::<Vec<_>>();
        let at = serde_json::json!({"format": 1, "writer": "x", "name": "n", "posts": posts(MAX_POSTS)});
        assert_eq!(read_index("w", at.to_string().as_bytes()).unwrap().posts.len(), MAX_POSTS);
        let mut json = write_index(&index());
        json.resize(MAX_BYTES, b' ');
        assert_eq!(read_index("w", &json).unwrap(), index());
        json.push(b' ');
        assert_eq!(read_index("w", &json).unwrap_err(), "w: index.json is above 1 MiB");
    }
}
