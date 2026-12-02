use std::sync::Once;

static INSTALL_CRYPTO_PROVIDER: Once = Once::new();

/// Installs the `ring` rustls [`CryptoProvider`](rustls::crypto::CryptoProvider)
/// as the process default, unless one is already installed.
///
/// Both the HTTP client and the WebSocket client read the process default:
/// reqwest is built without a provider of its own, so it panics on a client
/// build when none is installed, and rustls cannot choose one by itself when
/// feature unification compiles in more than one (`ring` and `aws-lc-rs`).
///
/// # Guarantees
///
/// - A process default is installed once this returns.
/// - A provider the process installed before is kept: installing `ring` then
///   fails, and that error is ignored.
pub(crate) fn ensure_crypto_provider() {
    INSTALL_CRYPTO_PROVIDER.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}
