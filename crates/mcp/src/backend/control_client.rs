//! A connection to a running DiaCraft app's control channel (`docs/control-protocol.md`).

use std::io::BufReader;
use std::net::{TcpStream, ToSocketAddrs};

use diacraft_engine::shown;
use serde_json::{Value, json};

use super::conn::Conn;
use super::deadline::Deadline;
use super::{ClientConfig, Clock, ConnectError, MOST_NAME};

/// The longest request line the app reads (4 MiB, `docs/control-protocol.md`). A longer one is refused by the app,
/// which then closes the connection, so it is not sent.
const MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;

/// The most characters of the app's own error text a message repeats.
const MOST_ERROR: usize = 2000;

/// The most addresses one name is tried at.
const MOST_ADDRESSES: usize = 8;

/// A connection to a running DiaCraft app's control channel (`docs/control-protocol.md`).
///
/// The app closes a connection that has been idle for five minutes, so a call first looks whether its connection is
/// still open and, if not, opens another and checks again who answers. Calls are one at a time: a request is sent,
/// and its answer read, before the next.
pub struct ControlClient {
    pub(super) addr: String,
    config: ClientConfig,
    conn: Option<Conn>,
    next_id: u64,
    /// The time its deadlines are read from: `Instant::now` in every program.
    clock: Clock,
}

impl ControlClient {
    /// Connects to `addr` (`127.0.0.1:7997`) with the default limits.
    pub fn connect(addr: &str) -> Result<ControlClient, ConnectError> {
        ControlClient::connect_with(addr, ClientConfig::default())
    }

    /// Connects to `addr` with these limits. Fails with [`ConnectError::NotDiacraft`] when another program answers.
    pub fn connect_with(addr: &str, config: ClientConfig) -> Result<ControlClient, ConnectError> {
        ControlClient::connect_clocked(addr, config, Clock::default())
    }

    /// [`ControlClient::connect_with`], with the time of the deadlines read from `clock`: the real time in every program.
    pub(crate) fn connect_clocked(addr: &str, config: ClientConfig, clock: Clock) -> Result<ControlClient, ConnectError> {
        let conn = open(addr, &config, &clock)?;
        // Request 1 was the question who answers.
        Ok(ControlClient { addr: addr.to_owned(), config, conn: Some(conn), next_id: 2, clock })
    }

    /// The address it was given.
    pub fn addr(&self) -> &str {
        &self.addr
    }

    /// Calls a method of the control channel: `Ok` is its `result`, `Err` why it did not work. An error says whether
    /// the request was sent: `nothing was sent` and `nothing was run` can be tried again as they are; `may have
    /// completed` cannot, before the document has been looked at.
    pub fn call(&mut self, method: &str, params: &Value) -> Result<Value, String> {
        let (name, addr) = (shown(method, MOST_NAME), shown(&self.addr, MOST_NAME));
        let mut request =
            encode_request(self.next_id, method, params).map_err(|e| format!("`{name}`: the request cannot be encoded: {e}; nothing was sent"))?;
        if request.len() > MAX_REQUEST_BYTES {
            return Err(format!("`{name}`: the request is {} bytes, and the app reads at most {MAX_REQUEST_BYTES}; nothing was sent", request.len()));
        }
        request.push(b'\n');
        self.ensure_open().map_err(|why| match why {
            ConnectError::NotDiacraft { app } => {
                format!("the program at {addr} is no longer DiaCraft (it says it is `{app}`); `{name}`: nothing was sent")
            }
            // The reason already says where (`... (at 127.0.0.1:7997)`).
            ConnectError::Refused(why) => format!("DiaCraft is not reachable: {why}; `{name}`: nothing was sent"),
        })?;
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let (reply_within, max_reply) = (self.config.reply, self.config.max_reply);
        let Some(conn) = self.conn.as_mut() else {
            return Err(format!("DiaCraft at {addr}: there is no connection (please report this bug); `{name}`: nothing was sent"));
        };
        let reply = match conn.roundtrip(&request, reply_within, max_reply) {
            Ok(reply) => reply,
            Err(e) => {
                self.conn = None;
                return Err(format!(
                    "DiaCraft at {addr}: `{name}` failed: {e}; the operation may have completed, so look at the document before trying again"
                ));
            }
        };
        self.read_reply(&addr, &name, id, reply)
    }

    /// The call's outcome, from the reply that came for request `id`. The result is moved out of the reply, not copied: it
    /// may be megabytes.
    fn read_reply(&mut self, addr: &str, name: &str, id: u64, mut reply: Value) -> Result<Value, String> {
        // A reply that names no request and says it did not work is the app turning the line away unread, because it is
        // full or the line is over its limit. Nothing ran. The app hangs up after it, so the next call opens a new connection.
        if turned_away(&reply) {
            self.conn = None;
            return Err(format!("DiaCraft at {addr} refused `{name}`: {}; nothing was run", error_text(&reply)));
        }
        if reply.get("id") != Some(&json!(id)) {
            self.conn = None;
            return Err(format!(
                "DiaCraft at {addr}: the reply to `{name}` is for another request (expected id {id}); the connection was dropped; the operation may have completed, so look at the document before trying again"
            ));
        }
        match reply.get("ok").and_then(Value::as_bool) {
            Some(true) => Ok(reply.get_mut("result").map_or(Value::Null, Value::take)),
            Some(false) => Err(error_text(&reply)),
            None => {
                self.conn = None;
                Err(format!(
                    "DiaCraft at {addr}: the reply to `{name}` says neither ok nor not ok; the connection was dropped; the operation may have completed"
                ))
            }
        }
    }

    /// Makes sure there is a usable connection, opening another (and asking again who answers) if the last is gone.
    fn ensure_open(&mut self) -> Result<(), ConnectError> {
        if self.conn.as_ref().is_some_and(Conn::is_usable) {
            return Ok(());
        }
        self.conn = None;
        self.conn = Some(open(&self.addr, &self.config, &self.clock)?);
        // Said out loud, because a quiet reconnect would hide a restart: the app that answers may be a new one with another
        // document, where the page a command names by its id is not the page the earlier commands meant.
        log::warn!(
            "the connection to the DiaCraft app at {} was gone and has been opened again; if the app was restarted its document is a different one, so look at it (doc_inspect) before using ids from before",
            shown(&self.addr, MOST_NAME)
        );
        Ok(())
    }
}

/// Whether `reply` is the app turning a line away before it read it: it says it did not work and names no request.
fn turned_away(reply: &Value) -> bool {
    reply.get("id").is_none_or(Value::is_null) && reply.get("ok") == Some(&Value::Bool(false))
}

/// What the app said went wrong in `reply`, escaped and cut short like any other text from it.
fn error_text(reply: &Value) -> String {
    shown(reply.get("error").and_then(Value::as_str).unwrap_or("unknown error"), MOST_ERROR)
}

/// Opens a connection to `addr` and checks that DiaCraft is on the other end.
fn open(addr: &str, config: &ClientConfig, clock: &Clock) -> Result<Conn, ConnectError> {
    let refused = |why: String| ConnectError::Refused(format!("{why} (at {})", shown(addr, MOST_NAME)));
    let candidates = addr.to_socket_addrs().map_err(|e| refused(format!("the address does not resolve: {e}")))?;
    let mut last = "the address names no host".to_owned();
    let mut stream = None;
    for candidate in candidates.take(MOST_ADDRESSES) {
        match TcpStream::connect_timeout(&candidate, config.connect) {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(e) => last = e.to_string(),
        }
    }
    let stream = stream.ok_or_else(|| refused(last))?;
    // A request is one small line: send it at once. A stream that cannot be tuned still works.
    let _ = stream.set_nodelay(true);
    let writer = stream.try_clone().map_err(|e| refused(e.to_string()))?;
    let mut conn = Conn { reader: BufReader::new(Deadline { stream, until: clock.now(), clock: clock.clone() }), writer };
    let question = format!("{}\n", json!({"id": 1, "method": "ui.inspect", "params": {}}));
    let reply =
        conn.roundtrip(question.as_bytes(), config.probe, config.max_reply).map_err(|e| refused(format!("it did not answer who it is: {e}")))?;
    // An app that is full, or that will not read the question, turns it away with a reply that names no request. What it said
    // is the reason to give, as it is for a call, and it is looked for before the id, which such a reply does not have.
    if turned_away(&reply) {
        return Err(refused(format!("the app refused the question who it is: {}", error_text(&reply))));
    }
    if reply.get("id") != Some(&json!(1)) {
        return Err(refused("its answer to who it is names another request".to_owned()));
    }
    let named = reply.get("result").and_then(|r| r.get("app")).and_then(Value::as_str);
    match (reply.get("ok"), named) {
        (Some(Value::Bool(true)), Some("diacraft")) => Ok(conn),
        (Some(Value::Bool(true)), Some(other)) => Err(ConnectError::NotDiacraft { app: shown(other, MOST_NAME) }),
        _ => Err(ConnectError::NotDiacraft { app: "unknown".to_owned() }),
    }
}

/// The request line for `method`, without its newline: `{"id", "method", "params"}`. The params are written from the
/// reference, not copied into a new value first: they may be megabytes.
fn encode_request(id: u64, method: &str, params: &Value) -> serde_json::Result<Vec<u8>> {
    let mut request = Vec::new();
    request.extend_from_slice(b"{\"id\":");
    serde_json::to_writer(&mut request, &id)?;
    request.extend_from_slice(b",\"method\":");
    serde_json::to_writer(&mut request, method)?;
    request.extend_from_slice(b",\"params\":");
    serde_json::to_writer(&mut request, params)?;
    request.push(b'}');
    Ok(request)
}
