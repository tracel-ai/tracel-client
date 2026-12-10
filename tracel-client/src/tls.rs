use std::sync::Arc;

use rustls::{ClientConfig, RootCertStore};
use rustls_native_certs::CertificateResult;
use rustls_platform_verifier::Verifier;

/// The TLS config of every connection this client opens, on the `ring` provider of its own
/// rather than on the process default: TLS 1.2 and 1.3, certificates checked by the platform
/// verifier, or against the bundled Mozilla roots on a system that has no CA certificate.
pub fn tls_config() -> Result<ClientConfig, rustls::Error> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()?;
    let config = match Verifier::new(provider) {
        Ok(verifier) => config
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(verifier)),
        Err(_) if has_no_certificate(&rustls_native_certs::load_native_certs()) => {
            tracing::debug!("The system has no CA certificate, using the bundled roots");
            config.with_root_certificates(RootCertStore::from_iter(
                webpki_roots::TLS_SERVER_ROOTS.iter().cloned(),
            ))
        }
        Err(error) => return Err(error),
    };
    Ok(config.with_no_client_auth())
}

/// A system whose certificates failed to load has some, and does not count as having none.
fn has_no_certificate(system: &CertificateResult) -> bool {
    system.certs.is_empty() && system.errors.is_empty()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use rustls::pki_types::CertificateDer;
    use rustls_native_certs::load_certs_from_paths;

    use super::*;

    #[test]
    fn given_no_certificate_location_when_checking_the_system_then_it_has_no_certificate() {
        let system = load_certs_from_paths(None, None);

        assert!(has_no_certificate(&system));
    }

    #[test]
    fn given_an_unreadable_certificate_file_when_checking_the_system_then_it_has_certificates() {
        let system = load_certs_from_paths(Some(Path::new("/does/not/exist.pem")), None);

        assert!(!has_no_certificate(&system));
    }

    #[test]
    fn given_a_loaded_certificate_when_checking_the_system_then_it_has_certificates() {
        let mut system = CertificateResult::default();
        system.certs.push(CertificateDer::from(vec![0]));

        assert!(!has_no_certificate(&system));
    }
}
