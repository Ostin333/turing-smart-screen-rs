// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

pub fn tls_config() -> TlsConfig {
    TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build()
}

pub fn agent(statuses_as_errors: bool) -> ureq::Agent {
    ureq::Agent::config_builder()
        .tls_config(tls_config())
        .http_status_as_error(statuses_as_errors)
        .timeout_global(Some(REQUEST_TIMEOUT))
        .build()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_request_fails_gracefully_instead_of_panicking() {
        let result = agent(true).get("https://127.0.0.1:9/").call();
        assert!(result.is_err());
    }

    #[test]
    #[ignore]
    fn reaches_openweathermap_over_https() {
        let result = agent(false).get("https://api.openweathermap.org/geo/1.0/direct?q=Kyiv&limit=1&appid=invalid").call();
        assert_eq!(result.expect("TLS handshake works").status().as_u16(), 401);
    }
}

