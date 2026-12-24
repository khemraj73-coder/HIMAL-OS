//! Authenticated loopback-only browser handoff endpoint.
//!
//! A faithful Rust port of the Python `integrations/loopback.py` protocol so
//! the existing Chromium/Firefox extension works unchanged:
//!
//! * binds `127.0.0.1` only (default port 8765),
//! * requires an exact extension `Origin`, an exact `Host` header, and a
//!   per-session `Authorization: Bearer <token>` (constant-time compared),
//! * accepts `POST /download` with a small JSON body `{url, filename?}`,
//! * rejects credential-bearing or non-HTTP(S) URLs, and
//! * answers CORS preflights only for configured extension origins.
//!
//! The server runs on std threads (like Python's `ThreadingHTTPServer`) so
//! the egui front end can own it without a Tokio runtime.

use anyhow::{Context, Result, bail};
use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

pub const DEFAULT_PORT: u16 = 8765;
const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_BODY_BYTES: usize = 16_384;

type EnqueueFn = Arc<dyn Fn(String, Option<String>) -> Result<String, String> + Send + Sync>;

/// Running loopback server. Dropping it without [`HandoffServer::stop`]
/// signals shutdown but does not block joining the accept thread.
pub struct HandoffServer {
    port: u16,
    token: String,
    shutdown: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl std::fmt::Debug for HandoffServer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HandoffServer")
            .field("port", &self.port)
            .field("token_configured", &!self.token.is_empty())
            .finish()
    }
}

impl HandoffServer {
    pub fn start<F>(
        token: &str,
        extension_origins: &[String],
        port: u16,
        enqueue: F,
    ) -> Result<Self>
    where
        F: Fn(String, Option<String>) -> Result<String, String> + Send + Sync + 'static,
    {
        if token.len() < 32 {
            bail!("Loopback token must contain at least 32 characters");
        }
        let listener =
            TcpListener::bind(("127.0.0.1", port)).context("Could not bind loopback handoff")?;
        listener
            .set_nonblocking(true)
            .context("Could not configure loopback listener")?;
        let actual_port = listener.local_addr()?.port();
        let token = Arc::new(token.to_owned());
        let origins = Arc::new(extension_origins.to_vec());
        let enqueue: EnqueueFn = Arc::new(enqueue);
        let shutdown = Arc::new(AtomicBool::new(false));
        let loop_shutdown = shutdown.clone();
        let thread = std::thread::spawn(move || {
            while !loop_shutdown.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let token = token.clone();
                        let origins = origins.clone();
                        let enqueue = enqueue.clone();
                        std::thread::spawn(move || {
                            handle_connection(stream, &token, &origins, &enqueue, actual_port);
                        });
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    Err(_) => {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                }
            }
        });
        Ok(Self {
            port: actual_port,
            token: token.as_ref().clone(),
            shutdown,
            thread: Some(thread),
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn stop(mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for HandoffServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
    }
}

/// Validate an exact browser-extension origin such as
/// `chrome-extension://<32-char id>` or `moz-extension://<uuid>`.
pub fn is_valid_extension_origin(value: &str) -> bool {
    if let Some(id) = value.strip_prefix("chrome-extension://") {
        return id.len() == 32
            && id.bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
    }
    if let Some(id) = value.strip_prefix("moz-extension://") {
        return id.len() == 36
            && id.bytes()
                .all(|byte| byte.is_ascii_hexdigit() || byte == b'-');
    }
    false
}

/// Generate a fresh 256-bit pairing token as 64 hex characters.
pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    #[cfg(unix)]
    {
        if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
            use std::io::Read as _;
            if file.read_exact(&mut bytes).is_ok() {
                return to_hex(&bytes);
            }
        }
    }
    // Fallback mixer (Windows has no /dev/urandom): time, pid and a process
    // counter through SplitMix64 gives unguessable-enough local tokens; the
    // token is only ever a loopback pairing secret shown once to the user.
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let seed = SystemTimeSeed::now()
        ^ u64::try_from(std::process::id()).unwrap_or(0).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ COUNTER.fetch_add(1, Ordering::Relaxed).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let mut state = seed;
    for chunk in bytes.chunks_mut(8) {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        chunk.copy_from_slice(&z.to_le_bytes()[..chunk.len()]);
    }
    to_hex(&bytes)
}

struct SystemTimeSeed;

impl SystemTimeSeed {
    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(0)
    }
}

fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn constant_time_eq(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    let mut diff = (left.len() ^ right.len()) as u32;
    let max = left.len().max(right.len());
    for index in 0..max {
        let l = left.get(index).copied().unwrap_or(0);
        let r = right.get(index).copied().unwrap_or(0);
        diff |= u32::from(l ^ r);
    }
    diff == 0
}

struct Request {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body_prefix: Vec<u8>,
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 1024];
    let header_end = loop {
        if let Some(position) = find_subsequence(&buffer, b"\r\n\r\n") {
            break position;
        }
        if buffer.len() > MAX_HEADER_BYTES {
            return None;
        }
        match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(count) => buffer.extend_from_slice(&chunk[..count]),
            Err(_) => return None,
        }
    };
    let head = String::from_utf8_lossy(&buffer[..header_end]).into_owned();
    let body_prefix = buffer[header_end + 4..].to_vec();
    let mut lines = head.split("\r\n");
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_owned();
    let path = parts.next()?.to_owned();
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(
                name.trim().to_ascii_lowercase(),
                value.trim().to_owned(),
            );
        }
    }
    Some(Request {
        method,
        path,
        headers,
        body_prefix,
    })
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn read_body(stream: &mut TcpStream, prefix: &[u8], length: usize) -> Option<Vec<u8>> {
    let mut body = prefix.to_vec();
    let mut chunk = [0u8; 1024];
    while body.len() < length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => body.extend_from_slice(&chunk[..count]),
            Err(_) => return None,
        }
    }
    body.truncate(length);
    Some(body)
}

fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        202 => "Accepted",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        503 => "Service Unavailable",
        _ => "Status",
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: u16,
    body: &str,
    origin: Option<&str>,
    extra_headers: &[(&str, &str)],
) {
    let mut response = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n",
        reason_phrase(status),
        body.len()
    );
    {
        use std::fmt::Write as _;
        if let Some(origin) = origin {
            let _ = write!(
                response,
                "Access-Control-Allow-Origin: {origin}\r\nVary: Origin\r\n"
            );
        }
        for (name, value) in extra_headers {
            let _ = write!(response, "{name}: {value}\r\n");
        }
    }
    response.push_str("\r\n");
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

fn json_error(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

fn handle_connection(
    mut stream: TcpStream,
    token: &str,
    origins: &[String],
    enqueue: &EnqueueFn,
    port: u16,
) {
    // Accepted sockets can inherit the listener's non-blocking flag on Unix.
    let _ = stream.set_blocking(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let Some(request) = read_request(&mut stream) else {
        let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    };
    let origin_header = request.headers.get("origin").cloned();
    let origin_ok = origin_header
        .as_deref()
        .is_some_and(|origin| origins.iter().any(|allowed| allowed == origin));
    let cors_origin = origin_ok.then(|| origin_header.as_deref().unwrap_or_default());
    let host_ok = request
        .headers
        .get("host")
        .is_some_and(|host| host.eq_ignore_ascii_case(&format!("127.0.0.1:{port}")));

    if request.method == "OPTIONS" {
        if !origin_ok || !host_ok {
            write_response(&mut stream, 403, &json_error("origin or host rejected"), cors_origin, &[]);
            return;
        }
        let origin = origin_header.as_deref().unwrap_or_default();
        write_response(
            &mut stream,
            204,
            "",
            Some(origin),
            &[
                ("Access-Control-Allow-Methods", "POST, OPTIONS"),
                ("Access-Control-Allow-Headers", "Authorization, Content-Type"),
                ("Access-Control-Max-Age", "300"),
            ],
        );
        return;
    }
    if request.method != "POST" {
        write_response(
            &mut stream,
            405,
            &json_error("method not allowed"),
            cors_origin,
            &[],
        );
        return;
    }
    if request.path != "/download" {
        write_response(&mut stream, 404, &json_error("not found"), cors_origin, &[]);
        return;
    }
    if !origin_ok || !host_ok {
        write_response(
            &mut stream,
            403,
            &json_error("origin or host rejected"),
            cors_origin,
            &[],
        );
        return;
    }
    let supplied = request.headers.get("authorization").map(String::as_str).unwrap_or("");
    let expected = format!("Bearer {token}");
    if !constant_time_eq(supplied, &expected) {
        write_response(&mut stream, 401, &json_error("unauthorized"), cors_origin, &[]);
        return;
    }
    let content_type = request
        .headers
        .get("content-type")
        .map(|value| value.split(';').next().unwrap_or("").trim())
        .unwrap_or("");
    if !content_type.eq_ignore_ascii_case("application/json") {
        write_response(
            &mut stream,
            415,
            &json_error("application/json required"),
            cors_origin,
            &[],
        );
        return;
    }
    let Some(length): Option<usize> = request
        .headers
        .get("content-length")
        .and_then(|value| value.parse().ok())
    else {
        write_response(
            &mut stream,
            400,
            &json_error("invalid content length"),
            cors_origin,
            &[],
        );
        return;
    };
    if !(1..=MAX_BODY_BYTES).contains(&length) {
        write_response(
            &mut stream,
            413,
            &json_error("request size rejected"),
            cors_origin,
            &[],
        );
        return;
    }
    let Some(body) = read_body(&mut stream, &request.body_prefix, length) else {
        write_response(
            &mut stream,
            400,
            &json_error("incomplete request body"),
            cors_origin,
            &[],
        );
        return;
    };
    let Ok(payload): Result<serde_json::Value, serde_json::Error> =
        serde_json::from_slice(&body)
    else {
        write_response(&mut stream, 400, &json_error("invalid JSON"), cors_origin, &[]);
        return;
    };
    let Some(object) = payload.as_object() else {
        write_response(
            &mut stream,
            400,
            &json_error("JSON object required"),
            cors_origin,
            &[],
        );
        return;
    };
    let url_value = object.get("url").and_then(|value| value.as_str());
    let filename_value = object.get("filename");
    let valid_url = url_value.is_some_and(|url| {
        url.len() <= 8_192
            && !url.chars().any(|c| (c as u32) < 32 || c as u32 == 127)
            && url::Url::parse(url).is_ok_and(|parsed| {
                matches!(parsed.scheme(), "http" | "https")
                    && parsed.host_str().is_some()
                    && parsed.username().is_empty()
                    && parsed.password().is_none()
            })
    });
    if !valid_url {
        write_response(
            &mut stream,
            400,
            &json_error("only credential-free HTTP/HTTPS URLs are accepted"),
            cors_origin,
            &[],
        );
        return;
    }
    let filename = match filename_value {
        None | Some(serde_json::Value::Null) => None,
        Some(value) => match value.as_str().filter(|name| name.len() <= 240) {
            Some(name) => Some(name.to_owned()),
            None => {
                write_response(
                    &mut stream,
                    400,
                    &json_error("invalid filename"),
                    cors_origin,
                    &[],
                );
                return;
            }
        },
    };
    let url = url_value.unwrap_or_default().to_owned();
    match enqueue(url, filename) {
        Ok(id) => {
            let body = serde_json::json!({ "accepted": true, "id": id }).to_string();
            write_response(&mut stream, 202, &body, cors_origin, &[]);
        }
        Err(_) => {
            write_response(
                &mut stream,
                503,
                &json_error("desktop app could not queue the download"),
                cors_origin,
                &[],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read as _, Write as _};
    use std::sync::Mutex;

    const ORIGIN: &str = "chrome-extension://abcdefghijklmnopqrstuvwx";
    const TOKEN: &str = "0123456789abcdef0123456789abcdef0123";

    fn raw_request(port: u16, request: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        let _ = stream.read_to_string(&mut response);
        response
    }

    fn post(port: u16, origin: &str, token: &str, body: &str) -> String {
        raw_request(
            port,
            &format!(
                "POST /download HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {origin}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            ),
        )
    }

    #[test]
    fn handoff_protocol_matches_python_extension_expectations() {
        let received: Arc<Mutex<Vec<(String, Option<String>)>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = received.clone();
        let server = HandoffServer::start(TOKEN, &[ORIGIN.to_owned()], 0, move |url, name| {
            sink.lock().unwrap().push((url, name));
            Ok("job-1".to_owned())
        })
        .unwrap();
        let port = server.port();

        // Valid request: accepted and queued.
        let response = post(
            port,
            ORIGIN,
            TOKEN,
            r#"{"url":"https://example.test/file.zip"}"#,
        );
        assert!(response.starts_with("HTTP/1.1 202"), "{response}");
        assert!(response.contains("\"accepted\":true"));
        assert_eq!(
            received.lock().unwrap().clone(),
            vec![(
                "https://example.test/file.zip".to_owned(),
                None
            )]
        );

        // Wrong token.
        let response = post(
            port,
            ORIGIN,
            "wrong-token-wrong-token-wrong-token",
            r#"{"url":"https://example.test/file.zip"}"#,
        );
        assert!(response.starts_with("HTTP/1.1 401"), "{response}");

        // Wrong origin.
        let response = post(
            port,
            "chrome-extension://zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
            TOKEN,
            r#"{"url":"https://example.test/file.zip"}"#,
        );
        assert!(response.starts_with("HTTP/1.1 403"), "{response}");

        // Credential-bearing URL refused.
        let response = post(
            port,
            ORIGIN,
            TOKEN,
            r#"{"url":"https://user:secret@example.test/file.zip"}"#,
        );
        assert!(response.starts_with("HTTP/1.1 400"), "{response}");

        // Unknown path.
        let response = raw_request(
            port,
            &format!(
                "POST /nope HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {ORIGIN}\r\nAuthorization: Bearer {TOKEN}\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"
            ),
        );
        assert!(response.starts_with("HTTP/1.1 404"), "{response}");

        // CORS preflight from the configured origin.
        let response = raw_request(
            port,
            &format!(
                "OPTIONS /download HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {ORIGIN}\r\nAccess-Control-Request-Method: POST\r\n\r\n"
            ),
        );
        assert!(response.starts_with("HTTP/1.1 204"), "{response}");
        assert!(response.contains("Access-Control-Allow-Origin"));

        server.stop();
    }

    #[test]
    fn short_tokens_are_rejected() {
        assert!(HandoffServer::start("too-short", &[ORIGIN.to_owned()], 0, |_, _| Ok("x".into()))
            .is_err());
    }

    #[test]
    fn extension_origin_validation() {
        assert!(is_valid_extension_origin(ORIGIN));
        assert!(is_valid_extension_origin(
            "moz-extension://123e4567-e89b-12d3-a456-426614174000"
        ));
        assert!(!is_valid_extension_origin("https://example.test"));
        assert!(!is_valid_extension_origin("chrome-extension://short"));
        assert!(!is_valid_extension_origin("chrome-extension://abcdefghijklmnopqrstuvwx/"));
        assert!(!is_valid_extension_origin(""));
    }

    #[test]
    fn generated_tokens_are_long_hex_and_unique() {
        let first = generate_token();
        let second = generate_token();
        assert_eq!(first.len(), 64);
        assert!(first.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(first, second);
    }

    #[test]
    fn constant_time_compare_checks_equality() {
        assert!(constant_time_eq("abc", "abc"));
        assert!(!constant_time_eq("abc", "abd"));
        assert!(!constant_time_eq("abc", "abcd"));
        assert!(!constant_time_eq("", "x"));
    }
}
