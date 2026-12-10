#[cfg(not(any(feature = "console", feature = "station")))]
compile_error!("tracel-client requires at least one of the `console` or `station` features");

pub mod error;
pub mod websocket;

mod http_client;
mod tls;
mod transport;
mod user_agent;

#[cfg(feature = "console")]
pub mod console;
#[cfg(feature = "station")]
pub mod station;

pub use error::{ApiErrorCode, ClientError};
pub use http_client::{TlsSetupError, http_client_builder};
pub use reqwest::Url;
pub use user_agent::{InvalidUserAgent, UserAgent};
pub use websocket::WebSocketClient;
