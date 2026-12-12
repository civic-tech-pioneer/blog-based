//! Publishing (TECHNICAL 4.1, 4.2, 5.6, 5.8, 5.11): the backend and name, the published
//! versions, and the files that put them on GitHub, as steps and one archive.

use crate::codec::{base64, sha256_hex, ustar};
use crate::exports::mods::blog_based::posts::Summary;
use crate::exports::mods::blog_based::publish::{Backend, Delivery, Guest, Repository, Settings};
use crate::format::{self, Index, IndexPost, Repo, Version, MAX_BYTES, MAX_POSTS};
use crate::kv::{get_json, put_json};
use crate::{ids, meta, text, title, Mod};
use serde::{Deserialize, Serialize};

/// C: the cap on `archive`'s answer in bytes, for every backend (TECHNICAL 5.11, measured there).
pub(crate) const ARCHIVE_CAP: usize = 12 << 20;
const PREFIX: &str = "blog-based-archive:";
const GITATTRIBUTES: &[u8] = b"* -text -ident -filter -working-tree-encoding\n";
const CHANNEL_LATER: &str = "publishing to a watane channel comes in a later version of blog-based";

/// `publish/settings` (TECHNICAL 4.1).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Stored {
    Channel(Option<String>),
    Github { owner: String, repo: String, branch: String },
}

#[derive(Serialize, Deserialize)]
struct StoredSettings {
    backend: Stored,
    name: String,
}

impl Guest for Mod {
    fn current() -> Settings {
        match get_json::<StoredSettings>("publish/settings") {
            None => Settings { backend: None, name: String::new(), address: None },
            Some(s) => Settings { address: address(&s.backend), backend: Some(to_wit(&s.backend)), name: s.name },
        }
    }

    fn choose(backend: Backend, name: String) -> Result<Settings, String> {
        let backend = match backend {
            Backend::Github(r) => {
                let repo = Repo { owner: r.owner, repo: r.repo, branch: r.branch };
                format::check_repository(&repo)?;
                Stored::Github { owner: repo.owner, repo: repo.repo, branch: repo.branch }
            }
            Backend::Channel(link) => {
                if let Some(link) = &link {
                    format::check_channel_link(link)?;
                }
                Stored::Channel(link)
            }
        };
        check_name(&name)?;
        put_json("publish/settings", &StoredSettings { backend, name });
        Ok(Self::current())
    }

    fn publish(id: String, version: u32) -> Result<Summary, String> {
        let settings = settings()?;
        let m = meta(&id).ok_or_else(|| format!("no post {id}"))?;
        if version == 0 || version > m.latest {
            return Err(format!("post {id} has no version {version}"));
        }
        let before = published(&id);
        let after = before.max(version);
        let site = collect(&settings, Some((&id, after)))?;
        if let Stored::Github { .. } = settings.backend {
            site.files()?;
        }
        put_json(&format!("published/{id}"), &after);
        let t = title(&text(&id, after).unwrap_or_default());
        Ok(Summary { id, title: t, version: after })
    }

    fn site() -> Result<Delivery, String> {
        let (repo, tar) = github_tar()?;
        let files = count_files(&tar);
        Ok(Delivery {
            files,
            archive_sha256: sha256_hex(&tar),
            archive_bytes: tar.len() as u32,
            steps: steps(&repo, &sha256_hex(&tar)),
        })
    }

    fn archive() -> Result<String, String> {
        let (_, tar) = github_tar()?;
        Ok(format!("{PREFIX}{}", base64(&tar)))
    }
}

fn check_name(name: &str) -> Result<(), String> {
    match format::text_rule(name, 56) {
        Ok(()) => Ok(()),
        Err("invalid character count") => Err("a name needs 1 to 56 characters".into()),
        Err(rule) => Err(format!("a name breaks watane's text rules: {rule}")),
    }
}

fn settings() -> Result<StoredSettings, String> {
    get_json("publish/settings").ok_or_else(|| "a backend is needed".to_string())
}

fn published(id: &str) -> u32 {
    get_json(&format!("published/{id}")).unwrap_or(0)
}

fn address(b: &Stored) -> Option<String> {
    match b {
        Stored::Github { owner, repo, branch } => Some(format!("github:{owner}/{repo}@{branch}")),
        Stored::Channel(link) => link.as_ref().map(|l| format!("{l}#blog-based-posts")),
    }
}

fn to_wit(b: &Stored) -> Backend {
    match b {
        Stored::Channel(link) => Backend::Channel(link.clone()),
        Stored::Github { owner, repo, branch } => {
            Backend::Github(Repository { owner: owner.clone(), repo: repo.clone(), branch: branch.clone() })
        }
    }
}

/// The published versions with their texts: versions 1 to `published/<id>` of each post, in the
/// writer's order (F-PUB-2, F-PUB-3); `with` counts post `id` as published up to `n`.
pub(crate) struct Site {
    pub index: Index,
    pub texts: Vec<(String, u32, String)>,
}

fn collect(settings: &StoredSettings, with: Option<(&str, u32)>) -> Result<Site, String> {
    let mut index = Index {
        format: 1,
        writer: address(&settings.backend).unwrap_or_default(),
        name: settings.name.clone(),
        posts: Vec::new(),
    };
    let mut texts = Vec::new();
    for id in ids() {
        let n = match with {
            Some((w, n)) if w == id => n,
            _ => published(&id),
        };
        if n == 0 {
            continue;
        }
        let mut versions = Vec::new();
        for v in 1..=n {
            let body = text(&id, v).ok_or_else(|| format!("post {id} has no version {v}"))?;
            if body.len() > MAX_BYTES {
                return Err(format!("{id} version {v} is above 1 MiB, which readers refuse"));
            }
            let t = title(&body);
            if let Err(rule) = format::text_rule(&t, 280) {
                return Err(format!("the title of {id} version {v} breaks watane's text rules: {rule}"));
            }
            versions.push(Version { version: v, title: t, sha256: sha256_hex(body.as_bytes()) });
            texts.push((id.clone(), v, body));
        }
        index.posts.push(IndexPost { id: id.clone(), versions });
    }
    let site = Site { index, texts };
    check_index(&site.index)?;
    Ok(site)
}

/// The index bounds that readers apply (TECHNICAL 4.2).
pub(crate) fn check_index(index: &Index) -> Result<(), String> {
    if index.posts.len() > MAX_POSTS || format::write_index(index).len() > MAX_BYTES {
        return Err("the index would be above 1 MiB or hold more than 10 000 posts, which readers refuse".into());
    }
    Ok(())
}

impl Site {
    /// The GitHub files of TECHNICAL 5.8, then `SHA256SUMS`, as one ustar archive within C.
    pub(crate) fn files(&self) -> Result<Vec<u8>, String> {
        let mut files: Vec<(String, Vec<u8>)> = vec![
            ("blog-based/.gitattributes".into(), GITATTRIBUTES.to_vec()),
            ("blog-based/index.json".into(), format::write_index(&self.index)),
        ];
        for (id, v, body) in &self.texts {
            files.push((format!("blog-based/posts/{id}/{v}.txt"), body.as_bytes().to_vec()));
        }
        let sums: String = files.iter().map(|(p, b)| format!("{}  {p}\n", sha256_hex(b))).collect();
        files.push(("blog-based/SHA256SUMS".into(), sums.into_bytes()));
        let size = files.iter().map(|(_, b)| 512 + b.len().div_ceil(512) * 512).sum::<usize>() + 1024;
        if answer_bytes(size) > ARCHIVE_CAP {
            return Err(format!("the published files would be above {ARCHIVE_CAP} bytes"));
        }
        ustar(&files)
    }
}

/// The byte size of `archive`'s answer for an archive of `tar` bytes.
pub(crate) fn answer_bytes(tar: usize) -> usize {
    PREFIX.len() + tar.div_ceil(3) * 4
}

fn github_tar() -> Result<(Repo, Vec<u8>), String> {
    let settings = settings()?;
    let repo = match &settings.backend {
        Stored::Github { owner, repo, branch } => {
            Repo { owner: owner.clone(), repo: repo.clone(), branch: branch.clone() }
        }
        Stored::Channel(_) => return Err(CHANNEL_LATER.into()),
    };
    let site = collect(&settings, None)?;
    if site.index.posts.is_empty() {
        return Err("nothing is published yet".into());
    }
    Ok((repo, site.files()?))
}

/// The number of members of an archive that `ustar` wrote.
fn count_files(tar: &[u8]) -> u32 {
    let (mut at, mut n) = (0, 0);
    while at + 512 <= tar.len() && tar[at] != 0 {
        let size = std::str::from_utf8(&tar[at + 124..at + 135]).ok().and_then(|s| usize::from_str_radix(s, 8).ok());
        at += 512 + size.unwrap_or(0).div_ceil(512) * 512;
        n += 1;
    }
    n
}

/// The steps that put the files on GitHub (TECHNICAL 5.8, 5.11). Each script runs under `sh`
/// whatever the agent's shell (zsh included), holds no single quote, and checks before it writes.
pub(crate) fn steps(repo: &Repo, archive_sha256: &str) -> Vec<String> {
    let Repo { owner, repo: name, branch } = repo;
    let sum = r#"if command -v shasum >/dev/null 2>&1; then sum() { shasum -a 256 "$@"; }; else sum() { sha256sum "$@"; }; fi"#;
    let fetch = format!(
        r#"set -eu; P=${{1:-}}; D=${{2:-}}; F=${{3:-}}; {sum}
test -n "$D" || {{ echo "DIR is empty: set it to the clone" >&2; exit 1; }}
test -d "$D" || {{ echo "DIR is not a folder: $D" >&2; exit 1; }}
if printf QQ== | base64 -d >/dev/null 2>&1; then b64d() {{ base64 -d; }}; else b64d() {{ base64 -D; }}; fi
t=$(mktemp -d); trap "rm -rf \"$t\"" EXIT
if [ -n "$F" ]; then cp "$F" "$t/site.tar"; else
test -n "$P" || {{ echo "PAGE is empty: set it to the page origin, or SITE_TAR to the downloaded blog-based-site.tar" >&2; exit 1; }}
curl -sf -X POST "$P/call" -H "Origin: $P" -H "Content-Type: application/json" -d "{{\"fn\":\"publish.archive\",\"args\":null}}" > "$t/answer" || {{ echo "cannot reach the page at $P" >&2; exit 1; }}
grep -o "blog-based-archive:[A-Za-z0-9+/=]*" "$t/answer" | head -n 1 | cut -d: -f2 | b64d > "$t/site.tar"; fi
(cd "$t" && echo "{archive_sha256}  site.tar" | sum -c >&2) || {{ echo "the archive does not match site: run the steps again, or download blog-based-site.tar again" >&2; exit 1; }}
tar -tvf "$t/site.tar" > "$t/list"; test -s "$t/list"
if grep -v "^-" "$t/list" >&2; then echo "the archive holds more than regular files" >&2; exit 1; fi
tar -tf "$t/site.tar" > "$t/names"
if grep -vxE "blog-based/([.]gitattributes|index[.]json|SHA256SUMS|posts/p[1-9][0-9]*/[1-9][0-9]*[.]txt)" "$t/names" >&2; then echo "the archive holds an unexpected path" >&2; exit 1; fi
mkdir "$t/x"; tar -xf "$t/site.tar" -C "$t/x"
(cd "$t/x" && sum -c blog-based/SHA256SUMS >&2)
cut -c67- "$t/x/blog-based/SHA256SUMS" | sort > "$t/listed"
(cd "$t/x" && find . -type f ! -path ./blog-based/SHA256SUMS | cut -c3- | sort) > "$t/found"
cmp -s "$t/listed" "$t/found" || {{ echo "SHA256SUMS does not list exactly the files" >&2; exit 1; }}
(cut -c67- "$t/x/blog-based/SHA256SUMS"; echo blog-based/SHA256SUMS) > "$t/move"
ok() {{ if [ -L "$D/$1" ] || {{ [ -e "$D/$1" ] && ! [ "$2" "$D/$1" ]; }}; then echo "the clone holds a link or an unexpected file at blog-based: $1 (do not push)" >&2; exit 1; fi; }}
while read -r p; do q=blog-based; ok "$q" -d; r=${{p#blog-based/}}; while [ "${{r#*/}}" != "$r" ]; do q=$q/${{r%%/*}}; r=${{r#*/}}; ok "$q" -d; done; ok "$p" -f; done < "$t/move"
while read -r p; do mkdir -p "$D/${{p%/*}}"; cp "$t/x/$p" "$D/$p"; done < "$t/move"
echo "wrote $(wc -l < "$t/move" | tr -d " ") files into $D/blog-based" >&2"#
    );
    let compare = format!(
        r#"set -eu; D=$1; {sum}
no() {{ echo "$1" >&2; echo "nothing was pushed; if step 3 made a commit, git -C \"$D\" reset --soft HEAD~1 undoes it" >&2; exit 1; }}
t=$(mktemp -d); trap "rm -rf \"$t\"" EXIT; cd "$D"
git cat-file -p HEAD:blog-based/SHA256SUMS > "$t/sums" 2>/dev/null || no "blog-based/SHA256SUMS is not committed: do not push"
cut -c67- "$t/sums" > "$t/paths"
while read -r p; do git cat-file -e "HEAD:$p" 2>/dev/null || no "$p is not committed: do not push"; mkdir -p "$t/c/${{p%/*}}"; git cat-file -p "HEAD:$p" > "$t/c/$p"; done < "$t/paths"
(cd "$t/c" && sum -c "$t/sums" >&2) || no "a committed file differs from SHA256SUMS: do not push"
cmp -s "$t/sums" blog-based/SHA256SUMS || no "the committed SHA256SUMS is not the one written: do not push"
echo "the commit holds the files byte for byte" >&2"#
    );
    vec![
        format!(
            "Set PAGE to this mod's page origin without the trailing / (preview: result.pages[0].url of `watane-dev serve --json`; app: the page's address), and DIR to the absolute path of a clone of https://github.com/{owner}/{name} checked out at branch {branch}. The repository must be public. A writer who saved blog-based-site.tar with the page's Download sets SITE_TAR to its absolute path instead of PAGE: step 2 then starts from that file, with the same checks. Each later step is one line of prose, then the command to run exactly as it is, under sh, bash, zsh or another POSIX shell, not fish or csh."
        ),
        format!("Fetch and check the files, and write them into $DIR/blog-based:\nsh -c '{fetch}' sh \"${{PAGE:-}}\" \"${{DIR:?DIR is empty: set it to the clone}}\" \"${{SITE_TAR:-}}\""),
        format!("Commit them, unless nothing changed:\ngit -C \"${{DIR:?set DIR to the clone}}\" add blog-based && {{ git -C \"$DIR\" diff --cached --quiet || git -C \"$DIR\" commit -q -m \"blog-based: publish\"; }}"),
        format!("Check the commit before you push:\nsh -c '{compare}' sh \"${{DIR:?set DIR to the clone}}\""),
        format!("Push with your own git login:\ngit -C \"${{DIR:?set DIR to the clone}}\" push origin HEAD:{branch}"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exports::mods::blog_based::posts::Guest as Posts;
    use crate::exports::mods::blog_based::publish::Guest as Publish;
    use crate::kv::imp::reset;

    fn github() -> Backend {
        Backend::Github(Repository { owner: "alice".into(), repo: "notes".into(), branch: "main".into() })
    }

    fn untar(tar: &[u8]) -> Vec<(String, Vec<u8>)> {
        let (mut at, mut out) = (0, Vec::new());
        while at + 512 <= tar.len() && tar[at] != 0 {
            let h = &tar[at..at + 512];
            let cut = |b: &[u8]| String::from_utf8(b.iter().take_while(|c| **c != 0).copied().collect()).unwrap();
            let (prefix, name) = (cut(&h[345..500]), cut(&h[0..100]));
            let path = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
            let size = usize::from_str_radix(std::str::from_utf8(&h[124..135]).unwrap(), 8).unwrap();
            out.push((path, tar[at + 512..at + 512 + size].to_vec()));
            at += 512 + size.div_ceil(512) * 512;
        }
        out
    }

    fn archive_files() -> Vec<(String, Vec<u8>)> {
        let a = <Mod as Publish>::archive().unwrap();
        let b64 = a.strip_prefix(PREFIX).unwrap();
        untar(&decode64(b64))
    }

    fn decode64(s: &str) -> Vec<u8> {
        let al = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut bits = 0u32;
        let (mut n, mut out) = (0, Vec::new());
        for c in s.bytes().filter(|c| *c != b'=') {
            bits = bits << 6 | al.iter().position(|a| *a == c).unwrap() as u32;
            n += 6;
            if n >= 8 {
                n -= 8;
                out.push((bits >> n) as u8);
            }
        }
        out
    }

    #[test]
    fn ac4_archive_holds_exactly_the_published_versions() {
        reset();
        <Mod as Posts>::write(None, "# One\n\nfirst".into()).unwrap();
        <Mod as Posts>::write(Some("p1".into()), "# One\r\n\r\nsecond\r\n".into()).unwrap();
        <Mod as Posts>::write(Some("p1".into()), "# One\n\nthird, unpublished".into()).unwrap();
        <Mod as Posts>::write(None, "never published".into()).unwrap();
        <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        assert_eq!(<Mod as Publish>::site().unwrap_err(), "nothing is published yet");
        let s = <Mod as Publish>::publish("p1".into(), 2).unwrap();
        assert_eq!((s.version, s.title.as_str()), (2, "One"));
        // F-PUB-2: publishing v2 publishes v1 too; F-PUB-3: v3 and the post never published are left out.
        let files = archive_files();
        let paths: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(
            paths,
            [
                "blog-based/.gitattributes",
                "blog-based/index.json",
                "blog-based/posts/p1/1.txt",
                "blog-based/posts/p1/2.txt",
                "blog-based/SHA256SUMS"
            ]
        ); // F-PUB-2, F-PUB-3
        assert_eq!(files[3].1, b"# One\r\n\r\nsecond\r\n"); // F-PUB-4: the text exactly as saved
        let index = format::read_index("w", &files[1].1).unwrap();
        assert_eq!(index.writer, "github:alice/notes@main");
        assert_eq!(index.posts[0].versions[1].sha256, sha256_hex(b"# One\r\n\r\nsecond\r\n"));
        let sums = String::from_utf8(files[4].1.clone()).unwrap();
        assert_eq!(sums.lines().count(), 4);
        assert!(sums.contains(&format!("{}  blog-based/posts/p1/2.txt", sha256_hex(&files[3].1))));
        let d = <Mod as Publish>::site().unwrap();
        let tar = decode64(<Mod as Publish>::archive().unwrap().strip_prefix(PREFIX).unwrap());
        assert_eq!((d.files, d.archive_sha256.clone(), d.archive_bytes as usize), (5, sha256_hex(&tar), tar.len()));
        assert!(d.steps.iter().any(|s| s.contains(&d.archive_sha256)));
        assert!(d.steps.iter().all(|s| !s.contains("second")), "no file content in the steps");
        // Equal state, equal archive.
        assert_eq!(<Mod as Publish>::archive().unwrap(), <Mod as Publish>::archive().unwrap());
    }

    #[test]
    fn ac2_publish_never_lowers() {
        reset();
        <Mod as Posts>::write(None, "a".into()).unwrap();
        <Mod as Posts>::write(Some("p1".into()), "b".into()).unwrap();
        <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        assert_eq!(<Mod as Publish>::publish("p1".into(), 2).unwrap().version, 2);
        assert_eq!(<Mod as Publish>::publish("p1".into(), 1).unwrap().version, 2); // F-PUB-4: publishing v1 after v2 withdraws nothing
    }

    #[test]
    fn ac5_bounds() {
        reset();
        <Mod as Posts>::write(None, "x".repeat(MAX_BYTES + 1)).unwrap();
        <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        assert_eq!(
            <Mod as Publish>::publish("p1".into(), 1).unwrap_err(),
            "p1 version 1 is above 1 MiB, which readers refuse"
        );
        // Ten texts of 1 MiB exceed the archive answer cap C.
        reset();
        <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        for i in 0..10 {
            <Mod as Posts>::write(None, format!("# {i}\n{}", "y".repeat(MAX_BYTES - 4))).unwrap();
        }
        let refused = (1..=10).find(|i| <Mod as Publish>::publish(format!("p{i}"), 1).is_err()).unwrap();
        assert!(refused > 1);
        assert_eq!(
            <Mod as Publish>::publish(format!("p{refused}"), 1).unwrap_err(),
            format!("the published files would be above {ARCHIVE_CAP} bytes")
        );
        assert_eq!(super::published(&format!("p{refused}")), 0, "a refused publish changes nothing");
        let many = Index {
            format: 1,
            writer: "w".into(),
            name: "n".into(),
            posts: (1..=MAX_POSTS as u32 + 1).map(|i| IndexPost { id: format!("p{i}"), versions: vec![] }).collect(),
        };
        assert!(check_index(&many).unwrap_err().starts_with("the index would be above 1 MiB"));
        assert_eq!(answer_bytes(3), PREFIX.len() + 4);
    }

    #[test]
    fn ac6_channel_site_comes_later() {
        reset();
        <Mod as Posts>::write(None, "a".into()).unwrap();
        let s = <Mod as Publish>::choose(Backend::Channel(None), "Alice".into()).unwrap();
        assert_eq!(s.address, None); // F-PUB-6: no address before the channel's first release
        <Mod as Publish>::publish("p1".into(), 1).unwrap();
        assert_eq!(<Mod as Publish>::site().unwrap_err(), CHANNEL_LATER);
        assert_eq!(<Mod as Publish>::archive().unwrap_err(), CHANNEL_LATER);
    }

    #[test]
    fn regress_s219_steps_hold_no_single_quote_inside_a_script() {
        let steps = steps(&Repo { owner: "o".into(), repo: "r".into(), branch: "main".into() }, &"0".repeat(64));
        for s in &steps {
            if let Some(body) = s.split_once("sh -c '").map(|(_, b)| b) {
                assert_eq!(body.matches('\'').count(), 1, "one closing quote: {s}");
            }
        }
    }

    #[test]
    fn regress_s222_steps_start_from_the_download() {
        let steps = steps(&Repo { owner: "o".into(), repo: "r".into(), branch: "main".into() }, &"0".repeat(64));
        assert!(steps.iter().any(|s| s.contains("blog-based-site.tar")), "no step starts from the Download: {steps:#?}");
    }

    #[test]
    fn steps_say_what_to_do() {
        let s = steps(&Repo { owner: "o".into(), repo: "r".into(), branch: "main".into() }, &"0".repeat(64));
        assert!(s[0].contains("under sh, bash, zsh or another POSIX shell, not fish or csh"), "{}", s[0]);
        assert!(s[1].contains("download blog-based-site.tar again"), "{}", s[1]);
        assert!(s[3].contains(r#"git cat-file -e "HEAD:$p""#) && s[3].contains("is not committed: do not push"), "{}", s[3]);
        assert!(s[3].contains("|| no \"blog-based/SHA256SUMS is not committed: do not push\""), "{}", s[3]);
        assert!(s[3].ends_with(r#"sh "${DIR:?set DIR to the clone}""#), "{}", s[3]);
        assert!(s[1].ends_with(r#"sh "${PAGE:-}" "${DIR:?DIR is empty: set it to the clone}" "${SITE_TAR:-}""#), "{}", s[1]);
        assert!(s[1].contains(r#"(cd "$t" && echo "0000"#) && !s[1].contains("$t/site.tar\" | sum"), "{}", s[1]);
        assert!(s[3].contains("nothing was pushed; if step 3 made a commit") && !s[3].contains("test -n"), "{}", s[3]);
    }

    #[test]
    fn regress_s224_recorded_site_is_steps() {
        let site: serde_json::Value = serde_json::from_str(crate::recorded_site::SITE).unwrap();
        let ok = &site["value"]["ok"];
        let want = steps(&Repo { owner: "test".into(), repo: "x".into(), branch: "main".into() }, ok["archive-sha256"].as_str().unwrap());
        let got: Vec<&str> = ok["steps"].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
        assert_eq!(got, want, "re-record tests/delivery/recorded/site.json");
        assert_eq!(ok["files"].as_u64(), Some(7));
    }

    #[test]
    fn p1_1_check_index_bounds_the_index_size() {
        let mut i = Index { format: 1, writer: "w".into(), name: String::new(), posts: vec![IndexPost { id: "p1".into(), versions: vec![] }] };
        i.name = "n".repeat(MAX_BYTES - format::write_index(&i).len());
        assert_eq!(format::write_index(&i).len(), MAX_BYTES);
        assert!(check_index(&i).is_ok());
        i.name.push('n');
        assert!(check_index(&i).unwrap_err().starts_with("the index would be above 1 MiB"));
        let posts = (1..=MAX_POSTS as u32).map(|n| IndexPost { id: format!("p{n}"), versions: vec![] }).collect();
        assert!(check_index(&Index { format: 1, writer: "w".into(), name: "n".into(), posts }).is_ok());
    }

    #[test]
    fn p1_1_collect_refuses_an_index_above_4_mib() {
        // One post of 12 000 versions with 280-character titles: an index of about 4.6 MB.
        reset();
        <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        let pad = "t".repeat(275);
        <Mod as Posts>::write(None, format!("# {pad}{:05}", 1)).unwrap();
        for v in 2..=12_000 {
            <Mod as Posts>::write(Some("p1".into()), format!("# {pad}{v:05}")).unwrap();
        }
        let e = <Mod as Publish>::publish("p1".into(), 12_000).unwrap_err();
        assert!(e.starts_with("the index would be above 1 MiB"), "{e}");
        assert_eq!(super::published("p1"), 0, "a refused publish changes nothing");
    }

    #[test]
    fn p1_1_files_stop_at_the_archive_cap() {
        let tar_max = (ARCHIVE_CAP - PREFIX.len()) / 4 * 3;
        assert!(answer_bytes(tar_max) <= ARCHIVE_CAP && answer_bytes(tar_max + 1) > ARCHIVE_CAP);
        let site = |len: usize| Site {
            index: Index { format: 1, writer: "w".into(), name: "n".into(), posts: vec![] },
            texts: vec![("p1".into(), 1, "x".repeat(len))],
        };
        // .gitattributes, index.json and SHA256SUMS take a header and one block each; the text a
        // header; the end two blocks.
        let last = tar_max / 512 * 512;
        let text = last - 3 * 1024 - 512 - 1024;
        assert_eq!(site(text).files().unwrap().len(), last);
        assert_eq!(site(text + 1).files().unwrap_err(), format!("the published files would be above {ARCHIVE_CAP} bytes"));
    }

    // The requirements of FUNCTIONAL 2.5 through the exported `publish` calls (the same calls the
    // page and an agent's tools make). tests/publish.json checks the same calls without the ids.

    fn channel_link() -> String {
        format!("watane:{}@https://a.example/", "y".repeat(52))
    }

    #[test]
    fn f_pub_choose_and_change_the_backend() {
        reset();
        let s = <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        assert!(matches!(s.backend, Some(Backend::Github(ref r)) if r.owner == "alice" && r.repo == "notes")); // F-PUB-1
        let s = <Mod as Publish>::choose(Backend::Channel(Some(channel_link())), "Alice".into()).unwrap();
        assert!(matches!(s.backend, Some(Backend::Channel(Some(ref l))) if *l == channel_link())); // F-PUB-1: changed later
        assert!(matches!(<Mod as Publish>::current().backend, Some(Backend::Channel(Some(_))))); // F-PUB-1
        <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        assert!(matches!(<Mod as Publish>::current().backend, Some(Backend::Github(_)))); // F-PUB-1: and back
    }

    #[test]
    fn f_pub_publishing_again_only_adds() {
        reset();
        <Mod as Posts>::write(None, "# One\r\n\r\nfirst  \n".into()).unwrap();
        <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        <Mod as Publish>::publish("p1".into(), 1).unwrap();
        let before = archive_files();
        let v1 = |files: &[(String, Vec<u8>)]| files.iter().find(|(p, _)| p == "blog-based/posts/p1/1.txt").unwrap().1.clone();
        assert_eq!(v1(&before), b"# One\r\n\r\nfirst  \n"); // F-PUB-4: exactly as saved
        <Mod as Posts>::write(Some("p1".into()), "# One\n\nsecond".into()).unwrap();
        <Mod as Posts>::write(None, "# Two".into()).unwrap();
        <Mod as Publish>::publish("p1".into(), 2).unwrap();
        <Mod as Publish>::publish("p2".into(), 1).unwrap();
        <Mod as Publish>::publish("p1".into(), 1).unwrap();
        let after = archive_files();
        assert_eq!(v1(&after), v1(&before)); // F-PUB-4: a published version never changes
        let paths = |f: &[(String, Vec<u8>)]| f.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>();
        assert!(paths(&before).iter().all(|p| paths(&after).contains(p))); // F-PUB-4: nothing withdrawn
        assert!(paths(&after).contains(&"blog-based/posts/p1/2.txt".into()) && paths(&after).contains(&"blog-based/posts/p2/1.txt".into())); // F-PUB-4: only added
        let sha = |f: &[(String, Vec<u8>)]| format::read_index("w", &f.iter().find(|(p, _)| p == "blog-based/index.json").unwrap().1).unwrap().posts[0].versions[0].sha256.clone();
        assert_eq!(sha(&after), sha(&before)); // F-PUB-4: its index entry stays
    }

    #[test]
    fn f_pub_holds_no_secret_and_sends_nothing() {
        reset();
        <Mod as Posts>::write(None, "# Mine\n\nprivate words".into()).unwrap();
        <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        <Mod as Publish>::publish("p1".into(), 1).unwrap();
        let d = <Mod as Publish>::site().unwrap();
        <Mod as Publish>::archive().unwrap();
        assert!(crate::kv::imp::gets().is_empty()); // F-PUB-5: blog-based itself sends no post anywhere
        // F-PUB-5: what the state holds names no account, password or token.
        let state = crate::kv::imp::STATE.with(|s| s.borrow().iter().map(|(k, v)| format!("{k}={}", String::from_utf8_lossy(v))).collect::<Vec<_>>().join("\n")).to_lowercase();
        for secret in ["account", "token", "password", "secret", "login", "credential"] {
            assert!(!state.contains(secret), "{secret} in the state"); // F-PUB-5
        }
        // F-PUB-5: the writer's own git puts the files on the backend.
        assert!(d.steps.last().unwrap().starts_with("Push with your own git login:") && d.steps.last().unwrap().contains("git -C"));
    }

    #[test]
    fn f_pub_address_once_chosen() {
        reset();
        assert_eq!(<Mod as Publish>::current().address, None); // F-PUB-6: nothing chosen
        let s = <Mod as Publish>::choose(github(), "Alice".into()).unwrap();
        assert_eq!(s.address.as_deref(), Some("github:alice/notes@main")); // F-PUB-6: GitHub, once chosen
        assert_eq!(<Mod as Publish>::current().address.as_deref(), Some("github:alice/notes@main")); // F-PUB-6
        assert_eq!(<Mod as Publish>::choose(Backend::Channel(None), "Alice".into()).unwrap().address, None); // F-PUB-6
        let s = <Mod as Publish>::choose(Backend::Channel(Some(channel_link())), "Alice".into()).unwrap();
        assert_eq!(s.address, Some(format!("{}#blog-based-posts", channel_link()))); // F-PUB-6: once the link is given
    }

    #[test]
    fn f_pub_publish_needs_a_backend() {
        reset();
        <Mod as Posts>::write(None, "a".into()).unwrap();
        assert_eq!(<Mod as Publish>::publish("p1".into(), 1).unwrap_err(), "a backend is needed"); // F-PUB-7
        assert_eq!(<Mod as Publish>::site().unwrap_err(), "a backend is needed"); // F-PUB-7
        assert_eq!(super::published("p1"), 0, "F-PUB-7: the refusal publishes nothing");
    }
}
