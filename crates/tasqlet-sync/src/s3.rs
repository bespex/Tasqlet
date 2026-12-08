//! S3 transport (A6): one client for every S3 service, parametrized by the provider list
//! (endpoint, signing region, addressing). Requests are signed with AWS Signature Version 4;
//! HTTPS through `reqwest` with `rustls` and bundled root certificates (A18).

use std::fmt::Write as _;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use reqwest::blocking::{Client, Response};
use reqwest::{Method, StatusCode};
use sha2::{Digest, Sha256};

use crate::{Key, Transport, TransportError};

/// Where the bucket name goes: into the path (`https://host/bucket/key`) or the host name
/// (`https://bucket.host/key`). From the provider list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Addressing {
    Path,
    Virtual,
}

/// Everything needed to reach one bucket. `secret_access_key` is a secret: keep it in the keyring
/// or the Android Keystore, never in a file or log (A5); `Debug` leaves it out.
#[derive(Clone)]
pub struct S3Config {
    /// `https://host[:port]`, without a path.
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    /// Folder inside the bucket for all objects, empty for the bucket root. Lets several vaults
    /// (or tests) share one bucket.
    pub prefix: String,
    pub addressing: Addressing,
    pub access_key_id: String,
    pub secret_access_key: String,
}

impl std::fmt::Debug for S3Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("S3Config")
            .field("endpoint", &self.endpoint)
            .field("region", &self.region)
            .field("bucket", &self.bucket)
            .field("prefix", &self.prefix)
            .field("addressing", &self.addressing)
            .field("access_key_id", &self.access_key_id)
            .finish_non_exhaustive()
    }
}

pub struct S3Transport {
    config: S3Config,
    client: Client,
    /// Scheme and host of the requests, bucket included for virtual addressing.
    base: String,
    host: String,
}

impl S3Transport {
    pub fn new(config: S3Config) -> Result<Self, TransportError> {
        let endpoint = config.endpoint.trim_end_matches('/');
        let (scheme, host) = endpoint
            .split_once("://")
            .filter(|(s, h)| (*s == "https" || *s == "http") && !h.is_empty() && !h.contains('/'))
            .ok_or_else(|| TransportError::Other(format!("invalid endpoint: {endpoint}")))?;
        if !config.prefix.is_empty() {
            Key::check(&config.prefix)?;
        }
        let host = match config.addressing {
            Addressing::Path => host.to_owned(),
            Addressing::Virtual => format!("{}.{host}", config.bucket),
        };
        let roots = webpki_root_certs::TLS_SERVER_ROOT_CERTS
            .iter()
            .filter_map(|c| reqwest::Certificate::from_der(c.as_ref()).ok());
        let client = Client::builder()
            .tls_certs_only(roots)
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| TransportError::Other(format!("HTTP client: {e}")))?;
        Ok(Self {
            base: format!("{scheme}://{host}"),
            host,
            config,
            client,
        })
    }

    /// Path of an object (or of the bucket for an empty key), already URI-encoded.
    fn path(&self, key: &str) -> String {
        let mut path = String::from("/");
        if self.config.addressing == Addressing::Path {
            path.push_str(&uri_encode(&self.config.bucket, false));
            path.push('/');
        }
        path.push_str(&uri_encode(&self.full(key), true));
        path
    }

    /// The object name in the bucket.
    fn full(&self, key: &str) -> String {
        match (self.config.prefix.as_str(), key) {
            ("", _) => key.to_owned(),
            (prefix, "") => prefix.to_owned(),
            (prefix, key) => format!("{prefix}/{key}"),
        }
    }

    fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: &[u8],
    ) -> Result<Response, TransportError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let amz_date = amz_date(now);
        let payload_hash = hex(&Sha256::digest(body));
        let mut query: Vec<(String, String)> = query
            .iter()
            .map(|(k, v)| (uri_encode(k, false), uri_encode(v, false)))
            .collect();
        query.sort();
        let query = query
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("&");
        let headers = [
            ("host", self.host.clone()),
            ("x-amz-content-sha256", payload_hash.clone()),
            ("x-amz-date", amz_date.clone()),
        ];
        let authorization = sign(&Signing {
            method: method.as_str(),
            path,
            query: &query,
            headers: &headers,
            payload_hash: &payload_hash,
            amz_date: &amz_date,
            region: &self.config.region,
            service: "s3",
            access_key_id: &self.config.access_key_id,
            secret: &self.config.secret_access_key,
        });
        let url = if query.is_empty() {
            format!("{}{path}", self.base)
        } else {
            format!("{}{path}?{query}", self.base)
        };
        self.client
            .request(method, url)
            .header("x-amz-content-sha256", payload_hash)
            .header("x-amz-date", amz_date)
            .header("authorization", authorization)
            .body(body.to_vec())
            .send()
            .map_err(|e| network_error(&e))
    }
}

impl S3Transport {
    fn bucket_path(&self) -> String {
        match self.config.addressing {
            Addressing::Path => format!("/{}", uri_encode(&self.config.bucket, false)),
            Addressing::Virtual => "/".to_owned(),
        }
    }

    fn full_prefix(&self, prefix: &str) -> String {
        if self.config.prefix.is_empty() {
            prefix.to_owned()
        } else {
            format!("{}/{prefix}", self.config.prefix)
        }
    }

    fn relative(&self, name: &str) -> Option<String> {
        if self.config.prefix.is_empty() {
            Some(name.to_owned())
        } else {
            name.strip_prefix(&format!("{}/", self.config.prefix))
                .map(str::to_owned)
        }
    }
}

impl Transport for S3Transport {
    fn list(&self, prefix: &str) -> Result<Vec<String>, TransportError> {
        let mut keys = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let mut query = vec![
                ("list-type", "2".to_owned()),
                ("prefix", self.full_prefix(prefix)),
            ];
            if let Some(t) = &token {
                query.push(("continuation-token", t.clone()));
            }
            let response = self.send(Method::GET, &self.bucket_path(), &query, b"")?;
            let body = expect_ok(response)?;
            keys.extend(
                xml_values(&body, "Key")
                    .into_iter()
                    .filter_map(|k| self.relative(&k))
                    .filter(|k| Key::check(k).is_ok()),
            );
            token = (xml_values(&body, "IsTruncated").first().map(String::as_str) == Some("true"))
                .then(|| {
                    xml_values(&body, "NextContinuationToken")
                        .into_iter()
                        .next()
                })
                .flatten();
            if token.is_none() {
                return Ok(keys);
            }
        }
    }

    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, TransportError> {
        Key::check(key)?;
        let response = self.send(Method::GET, &self.path(key), &[], b"")?;
        let status = response.status();
        let bytes = response.bytes().map_err(|e| network_error(&e))?;
        if status.is_success() {
            return Ok(Some(bytes.to_vec()));
        }
        match status_error(status, &String::from_utf8_lossy(&bytes)) {
            Missing::Object => Ok(None),
            Missing::Error(e) => Err(e),
        }
    }

    fn put(&self, key: &str, data: &[u8]) -> Result<(), TransportError> {
        Key::check(key)?;
        expect_ok(self.send(Method::PUT, &self.path(key), &[], data)?).map(drop)
    }

    fn delete(&self, key: &str) -> Result<(), TransportError> {
        Key::check(key)?;
        let response = self.send(Method::DELETE, &self.path(key), &[], b"")?;
        let status = response.status();
        let body = response.text().map_err(|e| network_error(&e))?;
        if status.is_success() {
            return Ok(());
        }
        match status_error(status, &body) {
            Missing::Object => Ok(()),
            Missing::Error(e) => Err(e),
        }
    }
}

fn expect_ok(response: Response) -> Result<String, TransportError> {
    let status = response.status();
    let body = response.text().map_err(|e| network_error(&e))?;
    if status.is_success() {
        return Ok(body);
    }
    Err(match status_error(status, &body) {
        // A 404 without a code on listing or writing: the bucket is missing.
        Missing::Object => TransportError::NotFound(status.to_string()),
        Missing::Error(e) => e,
    })
}

/// What a failed answer means: a missing object (normal for `get` and `delete`) or an error.
enum Missing {
    Object,
    Error(TransportError),
}

/// Sort an S3 error answer by its `<Code>` (the status where the code is missing, as in answers
/// to `HEAD` or from some servers), keeping status, code and `<Message>` as the detail.
fn status_error(status: StatusCode, body: &str) -> Missing {
    let first = |tag| xml_values(body, tag).into_iter().next().unwrap_or_default();
    let (code, message) = (first("Code"), first("Message"));
    let text = format!("{status} {code} {message}").trim().to_owned();
    Missing::Error(match code.as_str() {
        "NoSuchKey" => return Missing::Object,
        "" if status == StatusCode::NOT_FOUND => return Missing::Object,
        "NoSuchBucket" => TransportError::NotFound(text),
        "InvalidAccessKeyId"
        | "SignatureDoesNotMatch"
        | "InvalidToken"
        | "ExpiredToken"
        | "InvalidSecurity" => TransportError::Unauthorized(text),
        "RequestTimeTooSkewed" => TransportError::ClockSkew(text),
        // Backblaze B2 answers a wrong secret with "AccessDenied: Signature validation failed".
        "AccessDenied" if message.to_ascii_lowercase().contains("signature") => {
            TransportError::Unauthorized(text)
        }
        "AccessDenied" | "AllAccessDisabled" | "AccountProblem" => TransportError::Forbidden(text),
        "SlowDown" | "ServiceUnavailable" | "InternalError" | "QuotaExceeded" => {
            TransportError::Unavailable(text)
        }
        _ => match status {
            StatusCode::UNAUTHORIZED => TransportError::Unauthorized(text),
            StatusCode::FORBIDDEN => TransportError::Forbidden(text),
            s if s.is_server_error() || s == StatusCode::TOO_MANY_REQUESTS => {
                TransportError::Unavailable(text)
            }
            _ => TransportError::Other(text),
        },
    })
}

/// A request that got no answer: DNS, TLS, connection refused, timeout, broken connection.
fn network_error(e: &reqwest::Error) -> TransportError {
    TransportError::Unreachable(describe(e))
}

/// The error and its causes in one line (DNS, TLS, connection refused, …).
fn describe(e: &dyn std::error::Error) -> String {
    let mut text = e.to_string();
    let mut source = e.source();
    while let Some(s) = source {
        let _ = write!(text, ": {s}");
        source = s.source();
    }
    text
}

struct Signing<'a> {
    method: &'a str,
    /// URI-encoded path.
    path: &'a str,
    /// Canonical query string (encoded, sorted).
    query: &'a str,
    /// Headers to sign, names lower case, sorted by name.
    headers: &'a [(&'a str, String)],
    payload_hash: &'a str,
    amz_date: &'a str,
    region: &'a str,
    service: &'a str,
    access_key_id: &'a str,
    secret: &'a str,
}

/// The `Authorization` header of AWS Signature Version 4.
fn sign(s: &Signing<'_>) -> String {
    let canonical_headers: String = s
        .headers
        .iter()
        .map(|(k, v)| format!("{k}:{}\n", v.trim()))
        .collect();
    let signed_headers = s
        .headers
        .iter()
        .map(|(k, _)| *k)
        .collect::<Vec<_>>()
        .join(";");
    let canonical_request = format!(
        "{}\n{}\n{}\n{canonical_headers}\n{signed_headers}\n{}",
        s.method, s.path, s.query, s.payload_hash
    );
    let date = &s.amz_date[..8];
    let scope = format!("{date}/{}/{}/aws4_request", s.region, s.service);
    let to_sign = format!(
        "AWS4-HMAC-SHA256\n{}\n{scope}\n{}",
        s.amz_date,
        hex(&Sha256::digest(canonical_request.as_bytes()))
    );
    let k_date = hmac(format!("AWS4{}", s.secret).as_bytes(), date.as_bytes());
    let k_region = hmac(&k_date, s.region.as_bytes());
    let k_service = hmac(&k_region, s.service.as_bytes());
    let k_signing = hmac(&k_service, b"aws4_request");
    let signature = hex(&hmac(&k_signing, to_sign.as_bytes()));
    format!(
        "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed_headers}, Signature={signature}",
        s.access_key_id
    )
}

fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// URI encoding of SigV4: everything but `A-Z a-z 0-9 - _ . ~` as `%XX`, `/` kept in paths.
fn uri_encode(text: &str, keep_slash: bool) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        if b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'~')
            || (keep_slash && b == b'/')
        {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// `YYYYMMDDTHHMMSSZ` for seconds since 1970 (UTC).
fn amz_date(secs: u64) -> String {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rest = secs % 86_400;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// Text of every `<tag>…</tag>` in an XML answer, entities decoded. Enough for the flat answers
/// of S3 (list, errors).
fn xml_values(xml: &str, tag: &str) -> Vec<String> {
    let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(&close) else { break };
        out.push(
            after[..end]
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&apos;", "'")
                .replace("&amp;", "&"),
        );
        rest = &after[end + close.len()..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `get-vanilla` from the AWS Signature Version 4 test suite.
    #[test]
    fn signature_matches_the_aws_test_suite() {
        let headers = [
            ("host", "example.amazonaws.com".to_owned()),
            ("x-amz-date", "20150830T123600Z".to_owned()),
        ];
        let auth = sign(&Signing {
            method: "GET",
            path: "/",
            query: "",
            headers: &headers,
            payload_hash: &hex(&Sha256::digest(b"")),
            amz_date: "20150830T123600Z",
            region: "us-east-1",
            service: "service",
            access_key_id: "AKIDEXAMPLE",
            secret: "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
        });
        assert_eq!(
            auth,
            "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/service/aws4_request, \
             SignedHeaders=host;x-amz-date, \
             Signature=5fa00fa31553b73ebf1942676e86291e8372ff2a2260956d9b8aae1d763fbf31"
        );
    }

    #[test]
    fn dates_and_encoding() {
        assert_eq!(amz_date(1_440_938_160), "20150830T123600Z");
        assert_eq!(amz_date(951_782_400), "20000229T000000Z");
        assert_eq!(uri_encode("ops/a b/1.enc", true), "ops/a%20b/1.enc");
        assert_eq!(uri_encode("ops/", false), "ops%2F");
    }

    #[test]
    fn reads_list_answers() {
        let xml = "<ListBucketResult><IsTruncated>true</IsTruncated><Contents><Key>a/1</Key></Contents>\
                   <Contents><Key>a&amp;b</Key></Contents><NextContinuationToken>t=1</NextContinuationToken></ListBucketResult>";
        assert_eq!(xml_values(xml, "Key"), ["a/1", "a&b"]);
        assert_eq!(xml_values(xml, "NextContinuationToken"), ["t=1"]);
    }

    #[test]
    fn debug_hides_the_secret() {
        let c = S3Config {
            endpoint: "https://s3.example.com".into(),
            region: "r".into(),
            bucket: "b".into(),
            prefix: String::new(),
            addressing: Addressing::Path,
            access_key_id: "id".into(),
            secret_access_key: "very-secret".into(),
        };
        assert!(!format!("{c:?}").contains("very-secret"));
    }

    #[test]
    fn sorts_error_answers_by_what_the_user_can_do() {
        let answer = |status: u16, code: &str| {
            let body = format!("<Error><Code>{code}</Code><Message>m</Message></Error>");
            match status_error(StatusCode::from_u16(status).unwrap(), &body) {
                Missing::Object => None,
                Missing::Error(e) => Some(e),
            }
        };
        assert_eq!(answer(404, "NoSuchKey"), None);
        assert_eq!(
            answer(404, ""),
            None,
            "404 without a body, a missing object"
        );
        assert!(matches!(
            answer(404, "NoSuchBucket"),
            Some(TransportError::NotFound(_))
        ));
        for code in ["InvalidAccessKeyId", "SignatureDoesNotMatch"] {
            assert!(
                matches!(answer(403, code), Some(TransportError::Unauthorized(_))),
                "{code}"
            );
        }
        assert!(matches!(
            answer(401, "Whatever"),
            Some(TransportError::Unauthorized(_))
        ));
        assert!(matches!(
            answer(403, "AccessDenied"),
            Some(TransportError::Forbidden(_))
        ));
        let b2_wrong_secret = "<Error><Code>AccessDenied</Code><Message>Signature validation failed</Message></Error>";
        assert!(matches!(
            status_error(StatusCode::FORBIDDEN, b2_wrong_secret),
            Missing::Error(TransportError::Unauthorized(_))
        ));
        assert!(matches!(
            answer(403, "RequestTimeTooSkewed"),
            Some(TransportError::ClockSkew(_))
        ));
        assert!(matches!(
            answer(503, "SlowDown"),
            Some(TransportError::Unavailable(_))
        ));
        assert!(matches!(
            answer(500, ""),
            Some(TransportError::Unavailable(_))
        ));
        assert!(matches!(
            answer(400, "InvalidArgument"),
            Some(TransportError::Other(_))
        ));
        assert_eq!(
            answer(403, "AccessDenied").unwrap().to_string(),
            "access denied: 403 Forbidden AccessDenied m"
        );
    }

    #[test]
    fn a_closed_port_is_unreachable() {
        let t = S3Transport::new(S3Config {
            endpoint: "http://127.0.0.1:9".into(),
            region: "r".into(),
            bucket: "b".into(),
            prefix: String::new(),
            addressing: Addressing::Path,
            access_key_id: "id".into(),
            secret_access_key: "secret".into(),
        })
        .unwrap();
        let e = crate::probe(&t).unwrap_err();
        assert_eq!(e.step, crate::ProbeStep::Write);
        assert!(
            matches!(
                e.cause,
                crate::ProbeCause::Transport(TransportError::Unreachable(_))
            ),
            "{e}"
        );
    }

    /// The connection test against a real service, and its errors for the usual mistakes.
    #[test]
    fn the_connection_test_against_a_real_service() {
        use crate::{ProbeCause, ProbeStep, probe};
        let Some(t) = from_env() else { return };
        assert_eq!(probe(&t), Ok(()));
        assert!(t.list("").unwrap().is_empty(), "probe object left behind");

        let with = |change: fn(&mut S3Config)| {
            let mut config = t.config.clone();
            change(&mut config);
            let e = probe(&S3Transport::new(config.clone()).unwrap())
                .expect_err(&format!("probe must fail with {config:?}"));
            assert_eq!(e.step, ProbeStep::Write, "{e}");
            match e.cause {
                ProbeCause::Transport(e) => e,
                ProbeCause::Inconsistent(msg) => panic!("{msg}"),
            }
        };
        let wrong_secret = with(|c| c.secret_access_key.push('x'));
        assert!(
            matches!(wrong_secret, TransportError::Unauthorized(_)),
            "{wrong_secret}"
        );
        let unknown_key = with(|c| c.access_key_id = "0000000000000000000000000".into());
        assert!(
            matches!(unknown_key, TransportError::Unauthorized(_)),
            "{unknown_key}"
        );
        // Local servers in the CI create a missing bucket on the first write.
        if std::env::var_os("S3_TEST_CREATE_BUCKET").is_none() {
            let no_bucket = with(|c| c.bucket.push_str("-missing-7f3a"));
            assert!(
                matches!(no_bucket, TransportError::NotFound(_)),
                "{no_bucket}"
            );
        }
    }

    /// Against a real S3 service, if `S3_TEST_ENDPOINT` and friends are set (SeaweedFS in the CI,
    /// Backblaze B2 by hand); otherwise skipped. Works in a fresh folder of the bucket and leaves
    /// it empty.
    #[test]
    fn passes_the_conformance_checks_against_a_real_service() {
        let Some(t) = from_env() else { return };
        crate::conformance::check(&t);
    }

    /// Two devices sync through an encrypted vault in a fresh folder of a real bucket, a third
    /// joins; the folder is emptied afterwards.
    #[test]
    fn a_vault_works_against_a_real_service() {
        use crate::merge::LastWriterWins;
        use crate::{Doc, KdfParams, SyncState, Vault};
        use serde_json::json;
        let Some(t) = from_env() else { return };
        let vault = Vault::create(
            &t,
            "pw",
            KdfParams {
                memory_kib: 64,
                passes: 1,
            },
        )
        .unwrap();
        let round = |state: &mut SyncState, doc: &mut Doc| {
            let batch = state.observe_batch(doc);
            vault.push(state, &batch).unwrap();
            for b in vault.pull(state).unwrap().batches {
                state.merge(doc, &b, &LastWriterWins);
            }
            state.observe(doc);
            vault.ack(state).unwrap();
            vault.compact(state, doc, 2).unwrap();
        };
        let (mut a, mut b, mut c) = (
            SyncState::new("a"),
            SyncState::new("b"),
            SyncState::new("c"),
        );
        let (mut da, mut db, mut dc) = (Doc::new(), Doc::new(), Doc::new());
        da.insert("R/@".into(), json!(true));
        da.insert("R/title".into(), json!("over S3"));
        round(&mut a, &mut da);
        round(&mut b, &mut db);
        db.insert("R/note".into(), json!("from b"));
        round(&mut b, &mut db);
        round(&mut a, &mut da);
        round(&mut a, &mut da);
        round(&mut c, &mut dc);
        let result = (da == db, db == dc);
        for key in t.list("").unwrap() {
            t.delete(&key).unwrap();
        }
        assert_eq!(result, (true, true));
        assert_eq!(dc["R/note"], json!("from b"));
    }

    pub(crate) fn from_env() -> Option<S3Transport> {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        let config = S3Config {
            endpoint: var("S3_TEST_ENDPOINT")?,
            region: var("S3_TEST_REGION")?,
            bucket: var("S3_TEST_BUCKET")?,
            prefix: format!(
                "tasqlet-test-{}",
                hex(&crate::crypto::random::<6>().unwrap())
            ),
            addressing: if var("S3_TEST_ADDRESSING").as_deref() == Some("virtual") {
                Addressing::Virtual
            } else {
                Addressing::Path
            },
            access_key_id: var("S3_TEST_KEY_ID")?,
            secret_access_key: var("S3_TEST_SECRET")?,
        };
        let t = S3Transport::new(config).expect("S3 test config");
        if var("S3_TEST_CREATE_BUCKET").is_some() {
            // Local servers in the CI start without a bucket; "exists already" is fine.
            let status = t
                .send(Method::PUT, &t.bucket_path(), &[], b"")
                .unwrap()
                .status();
            assert!(
                status.is_success() || status == StatusCode::CONFLICT,
                "create bucket: {status}"
            );
        }
        Some(t)
    }
}
