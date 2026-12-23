use std::{
    io,
    net::{SocketAddr, TcpStream},
    thread,
    time::Duration,
};

use reqwest::Url;
use reqwest::header::{AUTHORIZATION, USER_AGENT};
use serde::{Serialize, de::DeserializeOwned};

use thiserror::Error;

use tungstenite::{
    Bytes, Connector, HandshakeError, Message, Utf8Bytes, WebSocket, client::IntoClientRequest,
    client_tls_with_config, stream::MaybeTlsStream,
};

mod protocol;

pub use protocol::*;

use crate::transport::{ApiTransport, Presented};

#[derive(Error, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum WebSocketError {
    #[error("Failed to connect WebSocket: {0}")]
    ConnectionError(String),
    #[error("WebSocket send error: {0}")]
    SendError(String),
    #[error("WebSocket receive error: {0}")]
    ReceiveError(String),
    #[error("WebSocket is not connected")]
    NotConnected,
    #[error("WebSocket cannot reconnect: {0}")]
    CannotReconnect(String),
    #[error("Serialization error: {0}")]
    SerializationError(String),
}

const DEFAULT_RECONNECT_DELAY: Duration = Duration::from_millis(1000);

/// How long a server may leave a connection, a handshake or a write waiting before it counts as
/// lost.
const SERVER_TIMEOUT: Duration = Duration::from_secs(30);

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;
struct ConnectedSocket {
    socket: Socket,
    url: Url,
    transport: ApiTransport,
    closed_on_purpose: bool,
}

#[derive(Default)]
pub struct WebSocketClient {
    state: Option<ConnectedSocket>,
}

impl WebSocketClient {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    #[allow(dead_code)]
    pub fn is_connected(&self) -> bool {
        self.state.is_some()
    }

    pub(crate) fn connect(
        &mut self,
        url: Url,
        transport: &ApiTransport,
    ) -> Result<(), WebSocketError> {
        let socket = open_socket(&url, transport)?;
        self.state = Some(ConnectedSocket {
            socket,
            url,
            transport: transport.clone(),
            closed_on_purpose: false,
        });
        Ok(())
    }

    /// The dead socket stays in place until a new one replaces it, so a failed attempt
    /// leaves the URL and transport for the next one.
    fn reconnect(&mut self) -> Result<(), WebSocketError> {
        let Some(previous) = self.state.as_ref() else {
            return Err(WebSocketError::CannotReconnect(
                "The websocket was never opened so it cannot be reconnected".to_string(),
            ));
        };
        let (url, transport) = (previous.url.clone(), previous.transport.clone());
        self.connect(url, &transport)
    }

    /// Sends a message over the WebSocket connection, waiting for a server that reads slower
    /// than this sends. If sending fails, it attempts to reconnect and resend the message.
    /// Returns an error if both attempts fail.
    pub fn send<I: Serialize>(&mut self, message: I) -> Result<(), WebSocketError> {
        self.active_socket()?;

        let json = serde_json::to_string(&message)
            .map_err(|e| WebSocketError::SerializationError(e.to_string()))?;

        self.send_frame_reconnecting_once_if_it_fails(Message::Text(Utf8Bytes::from(json)))
    }

    /// Sends a ping so that proxies between here and the server, which close a connection
    /// that carries nothing for a while, keep this one open while the caller has nothing to
    /// say. The server's pong is consumed by [`receive`](Self::receive). Like
    /// [`send`](Self::send), it reconnects once if the ping cannot be written.
    pub fn send_keepalive_ping(&mut self) -> Result<(), WebSocketError> {
        self.send_frame_reconnecting_once_if_it_fails(Message::Ping(Bytes::new()))
    }

    fn send_frame_reconnecting_once_if_it_fails(
        &mut self,
        frame: Message,
    ) -> Result<(), WebSocketError> {
        let socket = self.active_socket()?;

        match Self::attempt_send(socket, frame.clone()) {
            Ok(_) => Ok(()),
            Err(error) => {
                tracing::debug!(%error, "WebSocket send failed, attempting to reconnect...");
                thread::sleep(DEFAULT_RECONNECT_DELAY);
                self.reconnect()?;

                let socket = self.active_socket()?;
                Self::attempt_send(socket, frame)
            }
        }
    }

    /// Attempts to receive a message from the WebSocket. This is a non-blocking call.
    /// Returns `Ok(None)` if no message is available.
    ///
    /// A connection lost without [`close`](Self::close) having been called is reopened
    /// before this returns `Ok(None)`; the error is returned only when reopening fails.
    pub fn receive<T: DeserializeOwned>(&mut self) -> Result<Option<T>, WebSocketError> {
        let socket = self.active_socket()?;

        match read_without_waiting(socket) {
            Ok(msg) => match msg {
                Message::Text(text) => {
                    let deserialized: T = serde_json::from_str(&text)
                        .map_err(|e| WebSocketError::SerializationError(e.to_string()))?;
                    Ok(Some(deserialized))
                }
                Message::Binary(_) => {
                    tracing::warn!("Received unexpected binary message");
                    Ok(None)
                }
                Message::Ping(_) | Message::Pong(_) | Message::Close(_) => Ok(None),
                Message::Frame(frame) => {
                    tracing::warn!("Received unexpected frame message: {:?}", frame);
                    Ok(None)
                }
            },
            Err(tungstenite::Error::Io(ref e)) if e.kind() == std::io::ErrorKind::WouldBlock => {
                // No messages available
                Ok(None)
            }
            Err(e) if self.was_closed_on_purpose() => {
                Err(WebSocketError::ReceiveError(e.to_string()))
            }
            Err(e) => {
                tracing::debug!(error = %e, "WebSocket connection lost, attempting to reconnect...");
                thread::sleep(DEFAULT_RECONNECT_DELAY);
                self.reconnect()?;
                Ok(None)
            }
        }
    }

    fn attempt_send(socket: &mut Socket, frame: Message) -> Result<(), WebSocketError> {
        socket
            .send(frame)
            .map_err(|e| WebSocketError::SendError(e.to_string()))
    }

    /// Asks the server to close the connection. This does not wait for its answer.
    pub fn close(&mut self) -> Result<(), WebSocketError> {
        if let Some(connected) = self.state.as_mut() {
            connected.closed_on_purpose = true;
        }
        let socket = self.active_socket()?;
        socket
            .close(None)
            .map_err(|e| WebSocketError::SendError(e.to_string()))
    }

    fn was_closed_on_purpose(&self) -> bool {
        self.state
            .as_ref()
            .is_some_and(|connected| connected.closed_on_purpose)
    }

    /// Waits until the server has closed the connection too, which it does once it has read what
    /// was sent. Returns an error if the server says nothing for 30 seconds.
    pub fn wait_until_closed(&mut self) -> Result<(), WebSocketError> {
        let socket = self.active_socket()?;
        loop {
            match socket.read() {
                Ok(_) => {}
                Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed) => {
                    tracing::debug!("WebSocket connection closed");
                    break;
                }
                Err(e) => {
                    tracing::error!("WebSocket read error while waiting until closed: {e}");
                    return Err(WebSocketError::SendError(e.to_string()));
                }
            }
        }
        Ok(())
    }

    fn active_socket(&mut self) -> Result<&mut Socket, WebSocketError> {
        if let Some(socket) = self.state.as_mut() {
            Ok(&mut socket.socket)
        } else {
            Err(WebSocketError::NotConnected)
        }
    }
}

impl Drop for WebSocketClient {
    fn drop(&mut self) {
        _ = self.close();
    }
}

fn read_without_waiting(socket: &mut Socket) -> Result<Message, tungstenite::Error> {
    tcp_stream(socket).set_nonblocking(true)?;
    let read = socket.read();
    tcp_stream(socket).set_nonblocking(false)?;
    read
}

fn tcp_stream(socket: &Socket) -> &TcpStream {
    match socket.get_ref() {
        MaybeTlsStream::Plain(stream) => stream,
        MaybeTlsStream::Rustls(stream) => &stream.sock,
        _ => unimplemented!("Other TLS streams are not supported"),
    }
}

/// A 401 renews an app session's access token once before the handshake fails.
fn open_socket(url: &Url, transport: &ApiTransport) -> Result<Socket, WebSocketError> {
    let auth = transport.auth();
    let presented = auth
        .present()
        .map_err(|e| WebSocketError::ConnectionError(e.to_string()))?;
    match handshake(url, transport, &presented) {
        Err(tungstenite::Error::Http(response))
            if response.status() == tungstenite::http::StatusCode::UNAUTHORIZED =>
        {
            match auth
                .present_after_refusal(&presented)
                .map_err(|e| WebSocketError::ConnectionError(e.to_string()))?
            {
                Some(renewed) => handshake(url, transport, &renewed),
                None => Err(tungstenite::Error::Http(response)),
            }
        }
        outcome => outcome,
    }
    .map_err(|e| WebSocketError::ConnectionError(e.to_string()))
}

fn handshake(
    url: &Url,
    transport: &ApiTransport,
    presented: &Presented,
) -> Result<Socket, tungstenite::Error> {
    let mut request = url.as_str().into_client_request()?;
    let headers = request.headers_mut();
    headers.insert(USER_AGENT, transport.user_agent().header().clone());
    if let Some(value) = presented.header() {
        headers.insert(AUTHORIZATION, value.clone());
    }

    let stream = connect_to_any(&url.socket_addrs(|| None)?)?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(SERVER_TIMEOUT))?;
    stream.set_write_timeout(Some(SERVER_TIMEOUT))?;
    let tls = Connector::Rustls(transport.tls().clone());
    match client_tls_with_config(request, stream, None, Some(tls)) {
        Ok((socket, _)) => Ok(socket),
        Err(HandshakeError::Failure(error)) => Err(error),
        Err(HandshakeError::Interrupted(_)) => Err(io::Error::from(io::ErrorKind::TimedOut).into()),
    }
}

fn connect_to_any(addresses: &[SocketAddr]) -> io::Result<TcpStream> {
    let mut refused = io::Error::from(io::ErrorKind::AddrNotAvailable);
    for address in addresses {
        match TcpStream::connect_timeout(address, SERVER_TIMEOUT) {
            Ok(stream) => return Ok(stream),
            Err(error) => refused = error,
        }
    }
    Err(refused)
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::sync::mpsc::channel;

    use super::*;

    const MESSAGE_LEN: usize = 1024 * 1024;
    /// More than the buffers between a client and a server hold.
    const MESSAGES: usize = 64;

    #[test]
    fn given_a_server_that_stops_reading_for_a_while_when_sending_then_nothing_is_lost() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (progress, sent) = channel();
        let client = thread::spawn(move || {
            let transport = ApiTransport::new(format!("http://{address}").parse().unwrap());
            let mut client = WebSocketClient::new();
            client.connect(format!("ws://{address}").parse().unwrap(), &transport)?;
            for _ in 0..MESSAGES {
                client.send("m".repeat(MESSAGE_LEN))?;
                _ = progress.send(());
            }
            client.close()
        });
        let mut server = tungstenite::accept(listener.accept().unwrap().0).unwrap();
        drop(listener);

        while sent.recv_timeout(Duration::from_millis(200)).is_ok() {}
        let received = std::iter::from_fn(|| server.read().ok())
            .filter(Message::is_text)
            .count();

        assert!(client.join().unwrap().is_ok());
        assert_eq!(received, MESSAGES);
    }
}
