//! The HTTPS client of the sync: `reqwest` with `rustls` and bundled root certificates, because
//! the platform verifier of Android needs a JNI setup (A18).

use std::time::Duration;

use reqwest::blocking::Client;

/// A client that sends nothing but the request: no cookies, no `User-Agent`, no proxy credentials
/// from the user (the provider list is fetched without any identifier, A7).
pub(crate) fn client(timeout: Duration) -> reqwest::Result<Client> {
    let roots = webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .filter_map(|c| reqwest::Certificate::from_der(c.as_ref()).ok());
    Client::builder()
        .tls_certs_only(roots)
        .connect_timeout(Duration::from_secs(15))
        .timeout(timeout)
        .build()
}
