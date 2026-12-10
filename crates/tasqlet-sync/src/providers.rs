//! The list of storage providers the setup offers (Tasqlet-Android `docs/KONZEPT.md` 4.2, A7, A15,
//! A25). It lives in the public repository `bespex/Data` and is fetched from `main`; a copy ships
//! with the app for offline use and errors, and the fetched one is cached.
//!
//! The list is data, never instructions: [`parse`] checks it against the rules of
//! `providers.schema.json` and `providers.check.py` in `Data` and rejects the whole file if a
//! provider it knows breaks one. Unknown fields and providers of an unknown `kind` (a later
//! `webdav`) are skipped, so that additions to `v1` do not lock out released apps.
//!
//! The endpoint a provider leads to is shown to the user and confirmed before credentials are
//! entered; [`Provider::resolve`] builds it and refuses values that could change its host. Apps
//! store the confirmed endpoint with the setup and never derive it again from a later list.

use std::fmt;
use std::fs;
use std::io::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Where the list is fetched from: the only place in the code that names it.
pub const URL: &str =
    "https://raw.githubusercontent.com/bespex/Data/main/storage-providers/v1/providers.json";

/// The copy that ships with the app. Update it from `Data` before a release.
pub const BUNDLED: &str = include_str!("../providers/v1/providers.json");

/// Name of the cached copy in the cache folder of the app.
pub const CACHE_FILE: &str = "providers-v1.json";

/// Larger answers are refused: the list is a few kilobytes.
pub const MAX_SIZE: usize = 512 * 1024;

/// Signing region when a provider names none and lists no regions; what S3 services expect then.
pub const DEFAULT_SIGNING_REGION: &str = "us-east-1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Text {
    pub de: String,
    pub en: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Endpoint {
    /// `https://…` with placeholders `{region}` or `{<field key>}`.
    pub template: String,
    #[serde(default)]
    pub regions: Vec<Region>,
    pub signing_region: Option<String>,
}

/// Where the bucket name goes: into the path (`https://host/bucket/key`) or the host name
/// (`https://bucket.host/key`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Addressing {
    Path,
    Virtual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    S3,
}

/// One value the setup asks for. Values of fields with `secret` go to the keyring or the Android
/// Keystore, never into a file (A5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    pub key: String,
    pub label: Text,
    pub hint: Option<Text>,
    pub secret: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Links {
    pub signup: String,
    pub docs: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Steps {
    pub de: Vec<String>,
    pub en: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub endpoint: Endpoint,
    pub addressing: Addressing,
    pub fields: Vec<Field>,
    pub links: Links,
    pub steps: Steps,
    pub pricing: Text,
    pub notes: Option<Text>,
    /// The connection test of the app passed against this provider.
    pub tested: bool,
    /// When a person last checked prices and steps, `YYYY-MM-DD`.
    pub checked: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderList {
    /// Date of the last change, `YYYY-MM-DD`.
    pub updated: String,
    /// The providers this app knows how to use, in the order of the file.
    pub providers: Vec<Provider>,
}

/// Why a list was rejected; the text names the place in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListError(pub String);

impl fmt::Display for ListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "provider list rejected: {}", self.0)
    }
}

impl std::error::Error for ListError {}

#[derive(Deserialize)]
struct RawList {
    schema: Value,
    updated: String,
    providers: Vec<Value>,
}

/// Read and check a provider list.
pub fn parse(bytes: &[u8]) -> Result<ProviderList, ListError> {
    let err = |msg: String| ListError(msg);
    if bytes.len() > MAX_SIZE {
        return Err(err(format!("larger than {MAX_SIZE} bytes")));
    }
    let raw: RawList = serde_json::from_slice(bytes).map_err(|e| err(e.to_string()))?;
    if raw.schema != 1 {
        return Err(err(format!("schema must be 1, is {}", raw.schema)));
    }
    if !is_date(&raw.updated) {
        return Err(err(format!("updated: not a date: {:?}", raw.updated)));
    }
    let mut providers: Vec<Provider> = Vec::new();
    for (i, value) in raw.providers.into_iter().enumerate() {
        let kind = value
            .get("kind")
            .and_then(Value::as_str)
            .ok_or_else(|| err(format!("providers/{i}: kind missing")))?;
        if kind != "s3" {
            continue; // a kind this app does not know yet
        }
        let provider: Provider =
            serde_json::from_value(value).map_err(|e| err(format!("providers/{i}: {e}")))?;
        check(&provider).map_err(|msg| err(format!("providers/{}: {msg}", provider.id)))?;
        if providers.iter().any(|p| p.id == provider.id) {
            return Err(err(format!("providers/{}: duplicate id", provider.id)));
        }
        providers.push(provider);
    }
    Ok(ProviderList {
        updated: raw.updated,
        providers,
    })
}

/// The rules of the schema that serde does not enforce, and those of `providers.check.py`.
fn check(p: &Provider) -> Result<(), String> {
    ensure(matches_id(&p.id), || {
        format!("id {:?} must be a-z, 0-9 and -", p.id)
    })?;
    length("name", &p.name, 1, 60)?;
    https("endpoint/template", &p.endpoint.template)?;
    for r in &p.endpoint.regions {
        ensure(is_label(&r.id), || {
            format!("region id {:?} must be a-z, 0-9 and -", r.id)
        })?;
        length("region label", &r.label, 1, 200)?;
    }
    if let Some(s) = &p.endpoint.signing_region {
        length("signing_region", s, 1, 64)?;
    }
    ensure(!p.fields.is_empty(), || "no fields".to_owned())?;
    for (i, f) in p.fields.iter().enumerate() {
        ensure(matches_key(&f.key), || format!("field key {:?}", f.key))?;
        ensure(p.fields[..i].iter().all(|g| g.key != f.key), || {
            format!("duplicate field key {:?}", f.key)
        })?;
        text("field label", &f.label)?;
        if let Some(h) = &f.hint {
            text("field hint", h)?;
        }
    }
    let has = |key: &str| p.fields.iter().any(|f| f.key == key);
    if p.kind == Kind::S3 {
        ensure(
            has("bucket") && has("access_key_id") && has("secret_access_key"),
            || {
                "an s3 provider needs the fields bucket, access_key_id, secret_access_key"
                    .to_owned()
            },
        )?;
    }
    ensure(
        p.fields
            .iter()
            .all(|f| f.key != "secret_access_key" || f.secret),
        || "secret_access_key must be marked secret".to_owned(),
    )?;
    for name in placeholders(&p.endpoint.template) {
        if name == "region" {
            ensure(!p.endpoint.regions.is_empty(), || {
                "endpoint uses {region} but lists no regions".to_owned()
            })?;
        } else {
            ensure(has(name), || {
                format!("endpoint placeholder {{{name}}} has no field")
            })?;
        }
    }
    https("links/signup", &p.links.signup)?;
    if let Some(d) = &p.links.docs {
        https("links/docs", d)?;
    }
    for (lang, steps) in [("de", &p.steps.de), ("en", &p.steps.en)] {
        ensure((1..=12).contains(&steps.len()), || {
            format!("steps/{lang}: 1 to 12 steps")
        })?;
        for s in steps {
            length(&format!("steps/{lang}"), s, 1, 300)?;
        }
    }
    text("pricing", &p.pricing)?;
    if let Some(n) = &p.notes {
        text("notes", n)?;
    }
    ensure(is_date(&p.checked), || {
        format!("checked: not a date: {:?}", p.checked)
    })
}

fn ensure(ok: bool, msg: impl FnOnce() -> String) -> Result<(), String> {
    if ok { Ok(()) } else { Err(msg()) }
}

/// Length in characters, as JSON schema counts.
fn length(what: &str, s: &str, min: usize, max: usize) -> Result<(), String> {
    let n = s.chars().count();
    ensure((min..=max).contains(&n), || {
        format!("{what}: {min} to {max} characters, has {n}")
    })
}

fn text(what: &str, t: &Text) -> Result<(), String> {
    length(&format!("{what}/de"), &t.de, 1, 400)?;
    length(&format!("{what}/en"), &t.en, 1, 400)
}

/// `https://` and no white space (schema); for the endpoint also no path, query or user part, so
/// that the template can only name a host.
fn https(what: &str, url: &str) -> Result<(), String> {
    let rest = url.strip_prefix("https://");
    ensure(
        rest.is_some_and(|r| !r.is_empty() && !r.contains(char::is_whitespace)),
        || format!("{what}: must be an https address"),
    )?;
    if what == "endpoint/template" {
        let host = rest.unwrap_or_default();
        ensure(!host.contains(['/', '?', '#', '@', '\\']), || {
            format!("{what}: only scheme and host, no path")
        })?;
    }
    Ok(())
}

fn matches_id(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=40).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

fn matches_key(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=32).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

/// A DNS label in lower case: what may go into a host name.
pub(crate) fn is_label(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=63).contains(&b.len())
        && b[0] != b'-'
        && b[b.len() - 1] != b'-'
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// `YYYY-MM-DD`, a real day.
fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let num = |r: std::ops::Range<usize>| s.get(r)?.parse::<u32>().ok();
    let (Some(y), Some(m), Some(d)) = (num(0..4), num(5..7), num(8..10)) else {
        return false;
    };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    b.iter()
        .enumerate()
        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
        && (1..=days).contains(&d)
}

/// The names in `{…}` of a template.
fn placeholders(template: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else { break };
        out.push(&after[..end]);
        rest = &after[end + 1..];
    }
    out
}

/// The endpoint of a provider, as shown to the user for confirmation and stored with the setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedEndpoint {
    /// `https://host`, without a path.
    pub endpoint: String,
    pub signing_region: String,
    pub addressing: Addressing,
}

/// Why an endpoint could not be built from the user's choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    /// The provider lists regions and none was chosen, or the chosen one is no DNS label.
    UnknownRegion(String),
    /// A field the endpoint needs is empty.
    Missing(String),
    /// A value that goes into the host name has other characters than letters, digits and `-`.
    InvalidValue(String),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownRegion(r) => write!(f, "unknown region: {r:?}"),
            Self::Missing(k) => write!(f, "missing value for {k}"),
            Self::InvalidValue(k) => write!(f, "{k} may only hold letters, digits and -"),
        }
    }
}

impl std::error::Error for ResolveError {}

impl Provider {
    /// Fill in the endpoint template with the chosen region and the field values the template
    /// names. The region is one of [`Endpoint::regions`] or, because such lists are rarely complete,
    /// another one the user enters (`None` when the provider lists none). Region and values are put
    /// into the host in lower case and must be DNS labels, so nothing can lead elsewhere.
    pub fn resolve(
        &self,
        region: Option<&str>,
        value: impl Fn(&str) -> Option<String>,
    ) -> Result<ResolvedEndpoint, ResolveError> {
        let region = region.map(|r| r.trim().to_ascii_lowercase());
        let region = match (region, self.endpoint.regions.is_empty()) {
            (None, true) => None,
            (Some(r), false) if is_label(&r) => Some(r),
            (r, _) => return Err(ResolveError::UnknownRegion(r.unwrap_or_default())),
        };
        let region = region.as_deref();
        let mut endpoint = self.endpoint.template.clone();
        for name in placeholders(&self.endpoint.template) {
            let v = if name == "region" {
                region.unwrap_or_default().to_owned()
            } else {
                let v = value(name).unwrap_or_default().trim().to_ascii_lowercase();
                if v.is_empty() {
                    return Err(ResolveError::Missing(name.to_owned()));
                }
                if !is_label(&v) {
                    return Err(ResolveError::InvalidValue(name.to_owned()));
                }
                v
            };
            endpoint = endpoint.replace(&format!("{{{name}}}"), &v);
        }
        let signing_region = self
            .endpoint
            .signing_region
            .clone()
            .or_else(|| region.map(str::to_owned))
            .unwrap_or_else(|| DEFAULT_SIGNING_REGION.to_owned());
        Ok(ResolvedEndpoint {
            endpoint,
            signing_region,
            addressing: self.addressing,
        })
    }
}

/// Which copy of the list is in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Fresh,
    Cache,
    Bundled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub list: ProviderList,
    pub source: Source,
    /// What went wrong on the way (fetch failed, a copy rejected, cache not written), for a log or
    /// a hint; the list is usable regardless.
    pub problems: Vec<String>,
}

/// Choose the list to use: the fetched one if it is valid (and cache it), otherwise the newer of
/// the cached copy and the bundled one. `fetched` is the answer of [`fetch`], or an error when the
/// app is offline or did not fetch.
pub fn load(cache_dir: &Path, fetched: Result<Vec<u8>, String>) -> Loaded {
    let mut problems = Vec::new();
    let cache = cache_dir.join(CACHE_FILE);
    match fetched.map(|bytes| parse(&bytes).map(|list| (list, bytes))) {
        Ok(Ok((list, bytes))) => {
            if let Err(e) = write_atomic(cache_dir, &bytes) {
                problems.push(format!("cache not written: {e}"));
            }
            return Loaded {
                list,
                source: Source::Fresh,
                problems,
            };
        }
        Ok(Err(e)) => problems.push(format!("fetched list: {e}")),
        Err(e) => problems.push(format!("fetch: {e}")),
    }
    let bundled =
        parse(BUNDLED.as_bytes()).expect("the bundled provider list is checked by a test");
    let cached = match fs::read(&cache) {
        Ok(bytes) => match parse(&bytes) {
            Ok(list) => Some(list),
            Err(e) => {
                problems.push(format!("cached list: {e}"));
                let _ = fs::remove_file(&cache);
                None
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            problems.push(format!("cached list: {e}"));
            None
        }
    };
    match cached {
        Some(list) if list.updated > bundled.updated => Loaded {
            list,
            source: Source::Cache,
            problems,
        },
        _ => Loaded {
            list: bundled,
            source: Source::Bundled,
            problems,
        },
    }
}

/// Write beside the target and rename, so a reader never sees half a file.
fn write_atomic(dir: &Path, bytes: &[u8]) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let temp = dir.join(format!(".{CACHE_FILE}.tmp-{}", std::process::id()));
    let written = (|| {
        let mut file = fs::File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temp, dir.join(CACHE_FILE))
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}

/// Fetch the list from [`URL`]: a plain `GET` without cookies, `User-Agent` or anything else about
/// the user (A7). Blocking; call it off the UI thread.
#[cfg(feature = "http")]
pub fn fetch() -> Result<Vec<u8>, String> {
    fetch_from(URL)
}

#[cfg(feature = "http")]
fn fetch_from(url: &str) -> Result<Vec<u8>, String> {
    use std::io::Read as _;
    let client = crate::http::client(std::time::Duration::from_secs(20))
        .map_err(|e| format!("HTTP client: {e}"))?;
    let response = client.get(url).send().map_err(|e| e.to_string())?;
    let status = response.status();
    if !status.is_success() {
        return Err(status.to_string());
    }
    let mut bytes = Vec::new();
    response
        .take(MAX_SIZE as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_SIZE {
        return Err(format!("larger than {MAX_SIZE} bytes"));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn bundled() -> Value {
        serde_json::from_str(BUNDLED).unwrap()
    }

    fn parse_value(v: &Value) -> Result<ProviderList, ListError> {
        parse(v.to_string().as_bytes())
    }

    #[test]
    fn the_bundled_list_is_valid_and_offers_backblaze() {
        let list = parse(BUNDLED.as_bytes()).unwrap();
        assert!(list.providers.iter().any(|p| p.id == "backblaze-b2"));
        for p in &list.providers {
            assert!(
                p.fields
                    .iter()
                    .any(|f| f.key == "secret_access_key" && f.secret),
                "{}",
                p.id
            );
        }
    }

    /// Each change breaks one rule of the schema or of `providers.check.py`.
    #[test]
    fn rejects_a_list_that_breaks_a_rule() {
        type Change = fn(&mut Value);
        fn p(v: &mut Value) -> &mut Value {
            &mut v["providers"][0]
        }
        let cases: Vec<(&str, Change)> = vec![
            ("schema 2", |v| v["schema"] = json!(2)),
            ("updated no date", |v| v["updated"] = json!("2026-02-30")),
            ("id upper case", |v| p(v)["id"] = json!("Backblaze")),
            ("name missing", |v| {
                p(v).as_object_mut().unwrap().remove("name");
            }),
            ("name too long", |v| p(v)["name"] = json!("x".repeat(61))),
            ("http endpoint", |v| {
                p(v)["endpoint"]["template"] = json!("http://s3.example.com")
            }),
            ("endpoint with path", |v| {
                p(v)["endpoint"]["template"] = json!("https://evil.example/{region}")
            }),
            ("region id with dot", |v| {
                p(v)["endpoint"]["regions"][0]["id"] = json!("evil.example")
            }),
            ("unknown placeholder", |v| {
                p(v)["endpoint"]["template"] = json!("https://{account}.example.com")
            }),
            ("region placeholder without regions", |v| {
                p(v)["endpoint"]["regions"] = json!([])
            }),
            ("addressing", |v| p(v)["addressing"] = json!("dns")),
            ("secret not marked", |v| {
                for f in p(v)["fields"].as_array_mut().unwrap() {
                    if f["key"] == "secret_access_key" {
                        f["secret"] = json!(false);
                    }
                }
            }),
            ("bucket field missing", |v| {
                p(v)["fields"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|f| f["key"] != "bucket");
            }),
            ("duplicate field", |v| {
                let f = p(v)["fields"][0].clone();
                p(v)["fields"].as_array_mut().unwrap().push(f);
            }),
            ("label without en", |v| {
                p(v)["fields"][0]["label"] = json!({"de": "x"})
            }),
            ("signup over http", |v| {
                p(v)["links"]["signup"] = json!("http://example.com")
            }),
            ("13 steps", |v| p(v)["steps"]["de"] = json!(vec!["x"; 13])),
            ("empty step", |v| p(v)["steps"]["en"][0] = json!("")),
            ("tested as text", |v| p(v)["tested"] = json!("yes")),
            ("checked no date", |v| p(v)["checked"] = json!("Dezember")),
            ("duplicate id", |v| {
                let first = v["providers"][0].clone();
                v["providers"].as_array_mut().unwrap().push(first);
            }),
            ("kind missing", |v| {
                p(v).as_object_mut().unwrap().remove("kind");
            }),
        ];
        for (name, change) in cases {
            // Backblaze B2 first: it uses regions, the cases rely on that.
            let mut v = bundled();
            let list = v["providers"].as_array_mut().unwrap();
            let b2 = list.iter().position(|p| p["id"] == "backblaze-b2").unwrap();
            list.swap(0, b2);
            assert!(parse_value(&v).is_ok());
            change(&mut v);
            assert!(parse_value(&v).is_err(), "{name} must be rejected");
        }
        assert!(parse(b"not json").is_err());
        assert!(parse(&vec![b' '; MAX_SIZE + 1]).is_err());
    }

    #[test]
    fn skips_unknown_fields_and_kinds() {
        let mut v = bundled();
        let count = v["providers"].as_array().unwrap().len();
        v["comment"] = json!("added later");
        v["providers"][0]["logo"] = json!("https://example.com/logo.svg");
        v["providers"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "nextcloud", "kind": "webdav", "whatever": 1}));
        let list = parse_value(&v).unwrap();
        assert_eq!(list.providers.len(), count);
    }

    fn backblaze() -> Provider {
        parse(BUNDLED.as_bytes())
            .unwrap()
            .providers
            .into_iter()
            .find(|p| p.id == "backblaze-b2")
            .unwrap()
    }

    #[test]
    fn resolves_the_endpoint_of_a_region() {
        let r = backblaze()
            .resolve(Some("eu-central-003"), |_| None)
            .unwrap();
        assert_eq!(
            r,
            ResolvedEndpoint {
                endpoint: "https://s3.eu-central-003.backblazeb2.com".into(),
                signing_region: "eu-central-003".into(),
                addressing: Addressing::Path,
            }
        );
        // Not in the list, but a region the user may have: accepted, as long as it stays a label.
        assert_eq!(
            backblaze()
                .resolve(Some(" US-West-001 "), |_| None)
                .unwrap()
                .endpoint,
            "https://s3.us-west-001.backblazeb2.com"
        );
        for evil in ["evil.com", "a/b", "x@y", ""] {
            assert_eq!(
                backblaze().resolve(Some(evil), |_| None),
                Err(ResolveError::UnknownRegion(evil.into())),
                "{evil}"
            );
        }
        assert!(backblaze().resolve(None, |_| None).is_err());
    }

    #[test]
    fn field_values_cannot_change_the_host() {
        let mut p = backblaze();
        p.endpoint = Endpoint {
            template: "https://{account}.r2.example.com".into(),
            regions: vec![],
            signing_region: Some("auto".into()),
        };
        let resolve = |p: &Provider, v: &'static str| {
            p.resolve(None, move |k| (k == "account").then(|| v.into()))
        };
        let with = |v| resolve(&p, v);
        assert_eq!(
            with(" ABC123 ").unwrap().endpoint,
            "https://abc123.r2.example.com"
        );
        assert_eq!(with("abc123").unwrap().signing_region, "auto");
        for evil in ["evil.com/", "a.b", "x@evil.com", "a b", "-a"] {
            assert_eq!(
                with(evil),
                Err(ResolveError::InvalidValue("account".into())),
                "{evil}"
            );
        }
        assert_eq!(with(""), Err(ResolveError::Missing("account".into())));
        p.endpoint.signing_region = None;
        assert_eq!(
            resolve(&p, "abc").unwrap().signing_region,
            DEFAULT_SIGNING_REGION
        );
    }

    /// The bundled list with another `updated`, as bytes.
    fn list_of(updated: &str) -> Vec<u8> {
        let mut v = bundled();
        v["updated"] = json!(updated);
        v.to_string().into_bytes()
    }

    #[test]
    fn a_valid_fetched_list_wins_and_is_cached() {
        let dir = tempfile::tempdir().unwrap();
        let loaded = load(dir.path(), Ok(list_of("2000-01-01")));
        assert_eq!(loaded.source, Source::Fresh);
        assert_eq!(loaded.list.updated, "2000-01-01", "main is the truth");
        assert!(loaded.problems.is_empty());
        assert_eq!(
            fs::read(dir.path().join(CACHE_FILE)).unwrap(),
            list_of("2000-01-01")
        );
    }

    #[test]
    fn offline_the_newer_of_cache_and_bundled_copy_is_used() {
        let dir = tempfile::tempdir().unwrap();
        let offline = || Err("offline".to_owned());

        let loaded = load(dir.path(), offline());
        assert_eq!(loaded.source, Source::Bundled);
        assert_eq!(loaded.problems, ["fetch: offline"]);

        fs::write(dir.path().join(CACHE_FILE), list_of("2999-12-31")).unwrap();
        let loaded = load(dir.path(), offline());
        assert_eq!(loaded.source, Source::Cache);
        assert_eq!(loaded.list.updated, "2999-12-31");

        // After an app update the bundled copy may be newer than the cache.
        fs::write(dir.path().join(CACHE_FILE), list_of("2000-01-01")).unwrap();
        assert_eq!(load(dir.path(), offline()).source, Source::Bundled);
    }

    #[test]
    fn a_broken_fetched_or_cached_list_is_discarded() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(CACHE_FILE), list_of("2999-12-31")).unwrap();
        let loaded = load(dir.path(), Ok(b"{\"schema\": 1}".to_vec()));
        assert_eq!(
            loaded.source,
            Source::Cache,
            "a broken answer keeps the cache"
        );
        assert!(loaded.problems[0].starts_with("fetched list:"));

        fs::write(dir.path().join(CACHE_FILE), b"{ half").unwrap();
        let loaded = load(dir.path(), Err("offline".into()));
        assert_eq!(loaded.source, Source::Bundled);
        assert!(
            !dir.path().join(CACHE_FILE).exists(),
            "broken cache removed"
        );
    }

    /// The request carries nothing about the user: only the request line, host and accept.
    #[cfg(feature = "http")]
    #[test]
    fn the_fetch_sends_no_identifier() {
        use std::io::{BufRead, BufReader};
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/providers.json", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut headers = Vec::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
                headers.push(line.trim().to_ascii_lowercase());
            }
            let body = BUNDLED.as_bytes();
            let mut out = stream;
            write!(
                out,
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            out.write_all(body).unwrap();
            headers
        });
        let bytes = fetch_from(&url).unwrap();
        assert_eq!(bytes, BUNDLED.as_bytes());
        let headers = server.join().unwrap();
        assert_eq!(headers[0], "get /providers.json http/1.1");
        let names: Vec<&str> = headers[1..]
            .iter()
            .map(|h| h.split(':').next().unwrap())
            .collect();
        assert_eq!(names, ["accept", "host"], "{headers:?}");
    }

    /// Against GitHub, only with `PROVIDERS_FETCH_TEST=1`: the published list is valid for this
    /// app.
    #[cfg(feature = "http")]
    #[test]
    fn the_published_list_is_valid() {
        if std::env::var_os("PROVIDERS_FETCH_TEST").is_none() {
            return;
        }
        let list = parse(&fetch().unwrap()).unwrap();
        assert!(!list.providers.is_empty());
    }
}
