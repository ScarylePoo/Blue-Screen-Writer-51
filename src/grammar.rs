//! Grammar checking with LanguageTool (languagetool.org), which the user
//! installs.  The program talks only to a LanguageTool server on this
//! computer (`http://localhost:<port>/v2/check`); with the LanguageTool
//! folder named in Setup, Location of Files it starts that server itself
//! and stops it again on exit.  Nothing is sent anywhere else.

use crate::doc::{Code, El};
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::MenuLine;
use crate::ui::{Outcome, Screen, Wp};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Read, Write};
use std::net::{Ipv6Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// ================================================================ settings

#[derive(Clone, Debug, PartialEq)]
pub struct Cfg {
    /// The folder LanguageTool was unpacked into (with languagetool-server.jar).
    pub dir: Option<PathBuf>,
    pub port: u16,
    /// Seconds to wait for an answer.
    pub timeout: u32,
    /// Rule ids that are never reported (`grammar_rules_off=ID1,ID2`).
    pub rules_off: Vec<String>,
}

impl Default for Cfg {
    fn default() -> Self {
        Cfg { dir: None, port: 8081, timeout: 60, rules_off: vec![] }
    }
}

impl Cfg {
    /// One `key=value` line of settings.txt; false if not ours.
    pub fn load_kv(&mut self, k: &str, v: &str) -> bool {
        match k {
            "grammar_dir" => self.dir = (!v.is_empty()).then(|| PathBuf::from(v)),
            "grammar_port" => self.port = v.parse().ok().filter(|&p| p > 0).unwrap_or(8081),
            "grammar_timeout" => self.timeout = v.parse().unwrap_or(60).clamp(1, 600),
            "grammar_rules_off" => {
                self.rules_off = v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
            }
            _ => return false,
        }
        true
    }

    pub fn save_kv(&self) -> String {
        format!(
            "grammar_dir={}\ngrammar_port={}\ngrammar_timeout={}\ngrammar_rules_off={}\n",
            self.dir.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
            self.port,
            self.timeout,
            self.rules_off.join(",")
        )
    }
}

// ==================================================================== JSON

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(v) => v.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn str(&self) -> &str {
        match self {
            Json::Str(s) => s,
            _ => "",
        }
    }
    pub fn arr(&self) -> &[Json] {
        match self {
            Json::Arr(v) => v,
            _ => &[],
        }
    }
    fn text(&self, key: &str) -> String {
        self.get(key).map(|j| j.str().to_string()).unwrap_or_default()
    }
    fn count(&self, key: &str) -> Option<usize> {
        match self.get(key) {
            Some(Json::Num(n)) if *n >= 0.0 && n.fract() == 0.0 && *n < 1e12 => Some(*n as usize),
            _ => None,
        }
    }
}

struct JsonReader<'a> {
    s: &'a [u8],
    i: usize,
}

impl JsonReader<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }

    fn err<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("{what} at byte {}", self.i))
    }

    fn word(&mut self, w: &str, v: Json) -> Result<Json, String> {
        if self.s[self.i..].starts_with(w.as_bytes()) {
            self.i += w.len();
            Ok(v)
        } else {
            self.err("unexpected text")
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > 64 {
            return self.err("nested too deeply");
        }
        self.ws();
        match self.s.get(self.i) {
            None => self.err("unexpected end"),
            Some(b'{') => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.ws();
                    if self.s.get(self.i) == Some(&b'}') && v.is_empty() {
                        self.i += 1;
                        break;
                    }
                    if self.s.get(self.i) != Some(&b'"') {
                        return self.err("name expected");
                    }
                    let k = self.string()?;
                    self.ws();
                    if self.s.get(self.i) != Some(&b':') {
                        return self.err("':' expected");
                    }
                    self.i += 1;
                    v.push((k, self.value(depth + 1)?));
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            break;
                        }
                        _ => return self.err("',' or '}' expected"),
                    }
                }
                Ok(Json::Obj(v))
            }
            Some(b'[') => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.ws();
                    if self.s.get(self.i) == Some(&b']') && v.is_empty() {
                        self.i += 1;
                        break;
                    }
                    v.push(self.value(depth + 1)?);
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            break;
                        }
                        _ => return self.err("',' or ']' expected"),
                    }
                }
                Ok(Json::Arr(v))
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'n') => self.word("null", Json::Null),
            Some(_) => {
                let a = self.i;
                while self.i < self.s.len() && matches!(self.s[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
                    self.i += 1;
                }
                match std::str::from_utf8(&self.s[a..self.i]).ok().and_then(|t| t.parse::<f64>().ok()) {
                    Some(n) => Ok(Json::Num(n)),
                    None => self.err("value expected"),
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let h = self.s.get(self.i..self.i + 4).and_then(|b| std::str::from_utf8(b).ok()).and_then(|t| u32::from_str_radix(t, 16).ok());
        match h {
            Some(n) => {
                self.i += 4;
                Ok(n)
            }
            None => self.err("bad \\u escape"),
        }
    }

    /// At the opening quote.
    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let Some(&b) = self.s.get(self.i) else { return self.err("unfinished string") };
            self.i += 1;
            match b {
                b'"' => break,
                b'\\' => {
                    let Some(&e) = self.s.get(self.i) else { return self.err("unfinished string") };
                    self.i += 1;
                    let c = match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'"' | b'\\' | b'/' => e as char,
                        b'u' => {
                            let mut n = self.hex4()?;
                            // two \u escapes for one character outside the BMP
                            if (0xd800..0xdc00).contains(&n) && self.s[self.i..].starts_with(b"\\u") {
                                let back = self.i;
                                self.i += 2;
                                let lo = self.hex4()?;
                                if (0xdc00..0xe000).contains(&lo) {
                                    n = 0x10000 + ((n - 0xd800) << 10) + (lo - 0xdc00);
                                } else {
                                    self.i = back;
                                }
                            }
                            char::from_u32(n).unwrap_or('\u{fffd}')
                        }
                        _ => return self.err("bad escape"),
                    };
                    out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                }
                _ => out.push(b),
            }
        }
        String::from_utf8(out).or_else(|_| self.err("bad UTF-8"))
    }
}

pub fn parse_json(s: &str) -> Result<Json, String> {
    let mut r = JsonReader { s: s.as_bytes(), i: 0 };
    let v = r.value(0)?;
    r.ws();
    if r.i < r.s.len() {
        return r.err("text after the end");
    }
    Ok(v)
}

/// One problem LanguageTool found.  `offset`/`length` are in UTF-16 code
/// units of the text that was sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Match {
    pub message: String,
    pub short: String,
    pub offset: usize,
    pub length: usize,
    pub repl: Vec<String>,
    pub rule: String,
    pub desc: String,
    pub cat: String,
    pub url: String,
}

/// The matches in the answer of `/v2/check`, in text order.
pub fn parse_matches(body: &str) -> Result<Vec<Match>, String> {
    let j = parse_json(body)?;
    let Some(Json::Arr(ms)) = j.get("matches") else { return Err("no \"matches\"".into()) };
    let mut out = Vec::new();
    for m in ms {
        let (Some(offset), Some(length)) = (m.count("offset"), m.count("length")) else { continue };
        let rule = m.get("rule").cloned().unwrap_or(Json::Null);
        out.push(Match {
            message: m.text("message"),
            short: m.text("shortMessage"),
            offset,
            length,
            repl: m.get("replacements").map(|r| r.arr().iter().map(|x| x.text("value")).collect()).unwrap_or_default(),
            rule: rule.text("id"),
            desc: rule.text("description"),
            cat: rule.get("category").map(|c| c.text("name")).unwrap_or_default(),
            url: rule.get("urls").and_then(|u| u.arr().first()).map(|u| u.text("value")).unwrap_or_default(),
        });
    }
    out.sort_by_key(|m| (m.offset, m.length));
    Ok(out)
}

// ==================================================================== HTTP

/// Percent-encoding for `application/x-www-form-urlencoded`.
pub fn form_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + s.len() / 4);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fail {
    /// Nothing listens on the port.
    NoServer,
    /// LanguageTool does not know the language of this paragraph.
    Lang,
    Cancelled,
    Other(String),
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// The body of a chunked answer; None while the last chunk is missing.
fn dechunk(b: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut i = 0;
    loop {
        let e = i + find(&b[i..], b"\r\n")?;
        let line = std::str::from_utf8(&b[i..e]).ok()?;
        let n = usize::from_str_radix(line.split(';').next()?.trim(), 16).ok()?;
        i = e + 2;
        if n == 0 {
            return Some(out);
        }
        out.extend_from_slice(b.get(i..i + n)?);
        i += n + 2;
        if i > b.len() {
            return None;
        }
    }
}

/// Status and body of an HTTP/1.1 answer; None while it is incomplete
/// (`eof`: the server closed the connection).
fn parse_response(buf: &[u8], eof: bool) -> Option<Result<(u16, Vec<u8>), String>> {
    let short = || eof.then(|| Err("answer cut short".to_string()));
    let Some(h) = find(buf, b"\r\n\r\n") else { return short() };
    let head = String::from_utf8_lossy(&buf[..h]).into_owned();
    let body = &buf[h + 4..];
    let mut lines = head.split("\r\n");
    let status = lines.next().and_then(|l| l.split_whitespace().nth(1)).and_then(|s| s.parse::<u16>().ok());
    let Some(status) = status else { return Some(Err("not an HTTP answer".into())) };
    let (mut len, mut chunked) = (None, false);
    for l in lines {
        let Some((k, v)) = l.split_once(':') else { continue };
        match k.trim().to_ascii_lowercase().as_str() {
            "content-length" => len = v.trim().parse::<usize>().ok(),
            "transfer-encoding" => chunked = v.to_ascii_lowercase().contains("chunked"),
            _ => {}
        }
    }
    if chunked {
        return match dechunk(body) {
            Some(b) => Some(Ok((status, b))),
            None => short(),
        };
    }
    match len {
        Some(n) if body.len() >= n => Some(Ok((status, body[..n].to_vec()))),
        Some(_) => short(),
        None if eof => Some(Ok((status, body.to_vec()))),
        None => None,
    }
}

/// Where the LanguageTool server is and how long to wait for it.
#[derive(Clone, Debug)]
pub struct Conn {
    pub port: u16,
    pub connect: Duration,
    pub read: Duration,
    /// How long a server we start may take until it answers.
    pub start: Duration,
}

impl Conn {
    pub fn new(cfg: &Cfg) -> Conn {
        Conn {
            port: cfg.port,
            connect: Duration::from_millis(1500),
            read: Duration::from_secs(cfg.timeout as u64),
            start: Duration::from_secs(90),
        }
    }

    /// Only this computer is ever contacted.
    fn open(&self) -> Option<TcpStream> {
        let addrs = [SocketAddr::from(([127, 0, 0, 1], self.port)), SocketAddr::from((Ipv6Addr::LOCALHOST, self.port))];
        addrs.iter().find_map(|a| TcpStream::connect_timeout(a, self.connect).ok())
    }

    pub fn alive(&self) -> bool {
        self.open().is_some()
    }

    /// POST a form; returns the status and the body.
    pub fn post(&self, path: &str, form: &str, cancel: &AtomicBool) -> Result<(u16, String), Fail> {
        let mut s = self.open().ok_or(Fail::NoServer)?;
        let other = |e: std::io::Error| Fail::Other(format!("ERROR: LanguageTool: {e}"));
        let head = format!(
            "POST {path} HTTP/1.1\r\nHost: localhost:{}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\nAccept: application/json\r\nConnection: close\r\n\r\n",
            self.port,
            form.len()
        );
        let _ = s.set_write_timeout(Some(self.read.max(Duration::from_secs(1))));
        s.write_all(head.as_bytes()).and_then(|_| s.write_all(form.as_bytes())).and_then(|_| s.flush()).map_err(other)?;
        // short reads, so that Cancel and the time limit are noticed
        let _ = s.set_read_timeout(Some(Duration::from_millis(100)));
        let until = Instant::now() + self.read;
        let mut buf = Vec::new();
        let mut tmp = [0u8; 16384];
        loop {
            let eof = match s.read(&mut tmp) {
                Ok(0) => true,
                Ok(n) => {
                    buf.extend_from_slice(&tmp[..n]);
                    false
                }
                Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut | std::io::ErrorKind::Interrupted) => false,
                Err(_) if !buf.is_empty() => true,
                Err(e) => return Err(other(e)),
            };
            if let Some(r) = parse_response(&buf, eof) {
                let (status, body) = r.map_err(|e| Fail::Other(format!("ERROR: LanguageTool: {e}")))?;
                return Ok((status, String::from_utf8_lossy(&body).into_owned()));
            }
            if cancel.load(Ordering::Relaxed) {
                return Err(Fail::Cancelled);
            }
            if Instant::now() >= until {
                return Err(Fail::Other(format!("ERROR: LanguageTool did not answer within {} seconds", self.read.as_secs().max(1))));
            }
        }
    }
}

/// Check one text.  A language with a country LanguageTool does not know
/// (`pt-AO`) is tried again without it (`pt`); `known` remembers that.
pub fn check(conn: &Conn, text: &str, lang: &str, off: &[String], known: &mut HashMap<String, Option<String>>, cancel: &AtomicBool) -> Result<Vec<Match>, Fail> {
    let mut code = match known.get(lang) {
        Some(Some(c)) => c.clone(),
        Some(None) => return Err(Fail::Lang),
        None => lang.to_string(),
    };
    loop {
        let mut form = format!("text={}&language={}", form_encode(text), form_encode(&code));
        if !off.is_empty() {
            form.push_str(&format!("&disabledRules={}", form_encode(&off.join(","))));
        }
        let (status, body) = conn.post("/v2/check", &form, cancel)?;
        if status == 200 {
            known.insert(lang.to_string(), Some(code));
            return parse_matches(&body).map_err(|e| Fail::Other(format!("ERROR: LanguageTool answer not understood ({e})")));
        }
        if body.to_lowercase().contains("language code") {
            if let Some((base, _)) = code.split_once('-') {
                code = base.to_string();
                continue;
            }
            known.insert(lang.to_string(), None);
            return Err(Fail::Lang);
        }
        let line: String = body.lines().next().unwrap_or("").chars().take(44).collect();
        return Err(Fail::Other(format!("ERROR: LanguageTool: HTTP {status} {line}").trim_end().to_string()));
    }
}

// ============================================================== the server

/// The LanguageTool server this program started (stopped on exit).
static SERVER: Mutex<Option<std::process::Child>> = Mutex::new(None);

const JAR: &str = "languagetool-server.jar";

/// The server jar in `dir`, or in a folder directly inside it (the archive
/// unpacks into `LanguageTool-x.y`).
pub fn find_jar(dir: &Path) -> Option<PathBuf> {
    let p = dir.join(JAR);
    if p.is_file() {
        return Some(p);
    }
    let mut subs: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path().join(JAR)).filter(|p| p.is_file()).collect();
    subs.sort();
    subs.pop()
}

fn java() -> PathBuf {
    let exe = if cfg!(windows) { "java.exe" } else { "java" };
    if let Some(h) = std::env::var_os("JAVA_HOME") {
        let p = PathBuf::from(h).join("bin").join(exe);
        if p.is_file() {
            return p;
        }
    }
    PathBuf::from("java")
}

fn start_server(dir: &Path, port: u16) -> Result<(), Fail> {
    let Some(jar) = find_jar(dir) else {
        return Err(Fail::Other(format!("ERROR: {JAR} not found in {}", dir.display())));
    };
    // (a test or a scripted run starts no Java)
    if cfg!(test) || crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(Fail::Other("LanguageTool is not started in a headless run".into()));
    }
    let mut g = SERVER.lock().unwrap();
    if let Some(c) = g.as_mut() {
        if matches!(c.try_wait(), Ok(None)) {
            return Ok(()); // still starting
        }
    }
    let mut cmd = std::process::Command::new(java());
    cmd.arg("-cp").arg(&jar).arg("org.languagetool.server.HTTPServer").arg("--port").arg(port.to_string());
    cmd.current_dir(jar.parent().unwrap_or(dir));
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    match cmd.spawn() {
        Ok(c) => {
            *g = Some(c);
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(Fail::Other("ERROR: Java not found. LanguageTool needs Java (manual: Grammar checking)".into()))
        }
        Err(e) => Err(Fail::Other(format!("ERROR: LanguageTool could not be started — {e}"))),
    }
}

/// Stop the server, if this program started it.
pub fn shutdown() {
    if let Some(mut c) = SERVER.lock().unwrap().take() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

/// A server that answers on the port, started from `dir` if need be.
fn ensure_server(conn: &Conn, dir: Option<&Path>, cancel: &AtomicBool, note: &Mutex<String>) -> Result<(), Fail> {
    if conn.alive() {
        return Ok(());
    }
    let Some(dir) = dir else { return Err(Fail::NoServer) };
    start_server(dir, conn.port)?;
    *note.lock().unwrap() = "Starting LanguageTool".into();
    let until = Instant::now() + conn.start;
    loop {
        if conn.alive() {
            note.lock().unwrap().clear();
            return Ok(());
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(Fail::Cancelled);
        }
        let running = matches!(SERVER.lock().unwrap().as_mut().map(|c| c.try_wait()), Some(Ok(None)));
        if !running {
            return Err(Fail::Other(format!("ERROR: LanguageTool stopped right after starting (Java too old? port {} in use?)", conn.port)));
        }
        if Instant::now() >= until {
            return Err(Fail::Other(format!("ERROR: LanguageTool did not answer on port {} after starting", conn.port)));
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

// ============================================================== the worker

struct Req {
    text: String,
    lang: String,
    off: Vec<String>,
}

/// The thread that talks to the server, so that the screen stays alive.
struct Link {
    tx: Sender<Req>,
    rx: Receiver<Result<Vec<Match>, Fail>>,
    cancel: Arc<AtomicBool>,
    note: Arc<Mutex<String>>,
}

fn spawn_worker(conn: Conn, dir: Option<PathBuf>) -> Link {
    let (tx, req_rx) = std::sync::mpsc::channel::<Req>();
    let (rep_tx, rx) = std::sync::mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let note = Arc::new(Mutex::new(String::new()));
    let (c2, n2) = (cancel.clone(), note.clone());
    std::thread::spawn(move || {
        let mut ready = false;
        let mut known = HashMap::new();
        for r in req_rx {
            if !ready {
                match ensure_server(&conn, dir.as_deref(), &c2, &n2) {
                    Ok(()) => ready = true,
                    Err(e) => {
                        let _ = rep_tx.send(Err(e));
                        continue;
                    }
                }
            }
            if rep_tx.send(check(&conn, &r.text, &r.lang, &r.off, &mut known, &c2)).is_err() {
                break;
            }
        }
    });
    Link { tx, rx, cancel, note }
}

// ============================================================ text and map

/// A paragraph as sent to LanguageTool: its text and, for every character
/// of it, the element it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Chunk {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub map: Vec<usize>,
}

/// Longest text sent in one request; a longer paragraph is cut at a space.
const MAX_CHARS: usize = 8000;

/// Codes that end a paragraph (table cells are paragraphs of their own).
fn is_break(e: &El) -> bool {
    matches!(e, El::Code(Code::HRt | Code::HPg | Code::Row | Code::Cell | Code::TblDef { .. } | Code::TblOff))
}

/// The character an element stands for in the text; other codes
/// (attributes, fonts, notes, comments…) are left out.
fn text_char(e: &El) -> Option<char> {
    match e {
        El::Ch(c) => Some(*c),
        El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel | Code::Center | Code::CenterDot | Code::FlushRight) => Some('\t'),
        El::Code(Code::HardSpace) => Some('\u{a0}'),
        El::Code(Code::HardHyphen) => Some('-'),
        _ => None,
    }
}

/// The text of `start..end`.  Text marked as deleted (tracked changes) is
/// not part of it.
pub fn chunk_of(els: &[El], start: usize, end: usize) -> Chunk {
    let end = end.min(els.len());
    let mut c = Chunk { start, end, text: String::new(), map: Vec::new() };
    let mut del = 0usize;
    for (i, e) in els.iter().enumerate().take(end).skip(start) {
        match e {
            El::Code(Code::RevOn { del: true, .. }) => del += 1,
            El::Code(Code::RevOff { del: true }) => del = del.saturating_sub(1),
            _ => {}
        }
        if del > 0 {
            continue;
        }
        if let Some(ch) = text_char(e) {
            c.text.push(ch);
            c.map.push(i);
        }
    }
    c
}

/// The next paragraph with words in it at or after `from`, before `to`.
pub fn next_chunk(els: &[El], from: usize, to: usize) -> Option<Chunk> {
    let to = to.min(els.len());
    let mut s = from;
    loop {
        while s < to && is_break(&els[s]) {
            s += 1;
        }
        if s >= to {
            return None;
        }
        let (mut e, mut n) = (s, 0);
        while e < to && !is_break(&els[e]) {
            let ch = text_char(&els[e]);
            e += 1;
            if let Some(ch) = ch {
                n += 1;
                if n >= MAX_CHARS && ch.is_whitespace() {
                    break;
                }
            }
        }
        let c = chunk_of(els, s, e);
        if c.text.chars().any(|ch| ch.is_alphabetic()) {
            return Some(c);
        }
        s = e;
    }
}

/// Character positions (start, end) of a match given in UTF-16 code units.
pub fn char_range(text: &str, offset: usize, length: usize) -> (usize, usize) {
    let (mut a, mut b) = (None, None);
    let (mut u, mut n) = (0, 0);
    for c in text.chars() {
        if a.is_none() && u >= offset {
            a = Some(n);
        }
        if b.is_none() && u >= offset + length {
            b = Some(n);
        }
        u += c.len_utf16();
        n += 1;
    }
    let a = a.unwrap_or(n);
    (a, b.unwrap_or(n).max(a))
}

/// Replace the text `old`, whose characters are the elements `idx`, with
/// `new`.  Only the part that differs is touched, and only characters:
/// every code stays where it is.  `at` is where text goes when `idx` is
/// empty.  Returns the change in the number of elements.
pub fn replace_span(els: &mut Vec<El>, idx: &[usize], old: &str, new: &str, at: usize) -> isize {
    let old: Vec<char> = old.chars().collect();
    let new: Vec<char> = new.chars().collect();
    if old.len() != idx.len() {
        return 0;
    }
    let lim = old.len().min(new.len());
    let p = (0..lim).take_while(|&k| old[k] == new[k]).count();
    let s = (0..lim - p).take_while(|&k| old[old.len() - 1 - k] == new[new.len() - 1 - k]).count();
    let mid: Vec<usize> = idx[p..old.len() - s].iter().copied().filter(|&i| els[i].is_char()).collect();
    let ins = &new[p..new.len() - s];
    if mid.is_empty() {
        // nothing to overwrite: after the character before, so that the
        // new text has that character's attributes
        let pos = if p > 0 {
            idx[p - 1] + 1
        } else if let Some(&i) = idx.get(p) {
            i
        } else {
            at
        };
        let pos = pos.min(els.len());
        els.splice(pos..pos, ins.iter().map(|&c| El::Ch(c)));
        return ins.len() as isize;
    }
    let (n, m) = (mid.len(), ins.len());
    for k in 0..n.min(m) {
        els[mid[k]] = El::Ch(ins[k]);
    }
    if m > n {
        let last = mid[n - 1];
        els.splice(last + 1..last + 1, ins[n..].iter().map(|&c| El::Ch(c)));
    } else {
        for &i in mid[m..].iter().rev() {
            els.remove(i);
        }
    }
    m as isize - n as isize
}

// ================================================================ language

/// LanguageTool's code for one of the program's languages.
pub fn lt_code(lang: &str) -> Option<String> {
    let c = match lang {
        "DE" => "de-DE",
        "US" => "en-US",
        "UK" => "en-GB",
        "FR" => "fr",
        "IT" => "it",
        "ES" => "es",
        "RU" => "ru-RU",
        "AR" => "ar",
        "HE" | "CJK" => return None,
        _ => {
            // a dictionary the user added: pt_BR → pt-BR
            let l = crate::spell::lang_info(lang);
            return (l.code == lang).then(|| l.dict.replace('_', "-"));
        }
    };
    Some(c.to_string())
}

/// The language of a paragraph, found as the Speller finds it: a language
/// code in the document, else what the paragraph's words look like.
fn para_lang(wp: &Wp, c: &Chunk) -> String {
    let default = crate::spell::current_lang(wp);
    let els = &wp.ed_ref().doc.els;
    let at = c.map.first().copied().unwrap_or(c.start);
    let para = match crate::aids::lang_code_at(els, at) {
        Some(l) => crate::spell::lang_info(&l).code.to_string(),
        None => crate::aids::detect_paragraph_lang_with(els, at, &default, &|l, w| {
            Some(crate::spell::dictionary(l).map(|d| d.check(w)).unwrap_or(false))
        }),
    };
    let word = c.text.split(|ch: char| !ch.is_alphabetic()).find(|w| !w.is_empty()).unwrap_or("");
    crate::aids::lang_for_word(&para, &default, word)
}

// ============================================================== the screen

thread_local! {
    /// A check is waiting for the server: `step` wakes its screen.
    static WAITING: Cell<bool> = const { Cell::new(false) };
    /// Rules skipped with "Skip Rule", for the session.
    static SKIP: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// Tests: wait in the background as the window does.
    #[cfg(test)]
    static ASYNC: Cell<bool> = const { Cell::new(false) };
}

/// Called from the event loop while a check waits for the server.
pub fn step(wp: &mut Wp) -> bool {
    if !WAITING.get() {
        return false;
    }
    // wakes the Grammar screen, which looks for the answer
    wp.input(Input::Func(Func::Home));
    true
}

/// Scripts and tests wait for the answer; the window stays responsive.
fn blocking() -> bool {
    #[cfg(test)]
    if ASYNC.get() {
        return false;
    }
    cfg!(test) || crate::links::HEADLESS.load(Ordering::Relaxed)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Page,
    Doc,
    Block,
}

/// A match in the current paragraph: characters `a..b` of its text.
#[derive(Clone)]
struct Found {
    m: Match,
    a: usize,
    b: usize,
    text: String,
}

#[derive(Clone, PartialEq)]
enum St {
    Wait,
    Problem,
    Explain,
    Edit { len0: usize },
    Done(String),
}

const MAX_SUGGEST: usize = 20;

pub struct Grammar {
    st: St,
    link: Link,
    /// a request is with the worker
    pending: bool,
    pos: usize,
    end: usize,
    chunk: Option<Chunk>,
    queue: VecDeque<Found>,
    cur: Option<Found>,
    /// (rule, text) skipped once in the current paragraph (it is checked
    /// again after an edit)
    skipped: Vec<(String, String)>,
    skipped_at: usize,
    off: Vec<String>,
    found: usize,
    replaced: usize,
    unchecked: usize,
}

impl Drop for Grammar {
    fn drop(&mut self) {
        self.link.cancel.store(true, Ordering::Relaxed);
        WAITING.set(false);
    }
}

fn chars(s: &str, a: usize, b: usize) -> String {
    s.chars().skip(a).take(b.saturating_sub(a)).collect()
}

impl Grammar {
    fn new(wp: &mut Wp, kind: Kind) -> Grammar {
        let cfg = wp.settings.grammar.clone();
        let e = wp.ed();
        e.ensure_layout();
        let len = e.doc.els.len();
        let (pos, end) = match kind {
            Kind::Doc => (0, len),
            Kind::Block => {
                let r = e.block_range().unwrap_or((0, len));
                e.block_anchor = None;
                r
            }
            Kind::Page => {
                let li = e.layout.line_of(e.cursor);
                let pg = e.layout.lines[li].page;
                let s = e.layout.lines.iter().find(|l| l.page == pg).map(|l| l.start).unwrap_or(0);
                let t = e.layout.lines.iter().rev().find(|l| l.page == pg).map(|l| l.end).unwrap_or(len);
                (s, t)
            }
        };
        Grammar {
            st: St::Wait,
            link: spawn_worker(Conn::new(&cfg), cfg.dir.clone()),
            pending: false,
            pos,
            end,
            chunk: None,
            queue: VecDeque::new(),
            cur: None,
            skipped: Vec::new(),
            skipped_at: usize::MAX,
            off: cfg.rules_off,
            found: 0,
            replaced: 0,
            unchecked: 0,
        }
    }

    fn rules_off(&self) -> Vec<String> {
        let mut v = self.off.clone();
        SKIP.with(|s| v.extend(s.borrow().iter().cloned()));
        v.sort();
        v.dedup();
        v
    }

    fn summary(&self) -> String {
        let mut m = format!("Grammar: {} found, {} replaced", self.found, self.replaced);
        if self.unchecked > 0 {
            let s = if self.unchecked == 1 { "" } else { "s" };
            m.push_str(&format!("; {} paragraph{s} not checked (language)", self.unchecked));
        }
        m
    }

    fn finish(&mut self, msg: String) {
        WAITING.set(false);
        self.cur = None;
        self.queue.clear();
        self.st = St::Done(msg);
    }

    fn fail(&mut self, wp: &Wp, f: Fail) {
        let msg = match f {
            Fail::NoServer => {
                let port = wp.settings.grammar.port;
                // (the key of Location of Files in the interface in use)
                let key = if crate::dlg::on() { '3' } else { 'G' };
                format!("ERROR: No LanguageTool on port {port} (Setup, Location of Files, {key}; see manual)")
            }
            Fail::Cancelled | Fail::Lang => self.summary(),
            Fail::Other(m) => m,
        };
        self.finish(msg);
    }

    /// The answer for the current paragraph.
    fn take(&mut self, ms: Vec<Match>) {
        let Some(c) = &self.chunk else { return };
        let off = self.rules_off();
        for m in ms {
            let (a, b) = char_range(&c.text, m.offset, m.length);
            let text = chars(&c.text, a, b);
            if off.contains(&m.rule) || self.skipped.iter().any(|(r, t)| *r == m.rule && *t == text) {
                continue;
            }
            self.queue.push_back(Found { m, a, b, text });
        }
    }

    /// Go on until there is something to show: a problem, the end, or
    /// (in the window) a wait for the server.
    fn run(&mut self, wp: &mut Wp) {
        loop {
            if self.pending {
                let r = if blocking() {
                    self.link.rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
                } else {
                    self.link.rx.recv_timeout(Duration::from_millis(30))
                };
                match r {
                    Err(RecvTimeoutError::Timeout) => {
                        self.st = St::Wait;
                        WAITING.set(true);
                        return;
                    }
                    Err(RecvTimeoutError::Disconnected) => return self.finish("ERROR: Grammar check stopped unexpectedly".into()),
                    Ok(Err(Fail::Lang)) => self.unchecked += 1,
                    Ok(Err(f)) => return self.fail(wp, f),
                    Ok(Ok(ms)) => self.take(ms),
                }
                self.pending = false;
                WAITING.set(false);
                continue;
            }
            let off = self.rules_off();
            while let Some(f) = self.queue.pop_front() {
                if off.contains(&f.m.rule) {
                    continue;
                }
                let Some(c) = &self.chunk else { break };
                wp.ed().cursor = c.map.get(f.a).copied().unwrap_or(c.end);
                self.found += 1;
                self.cur = Some(f);
                self.st = St::Problem;
                return;
            }
            // the next paragraph
            if let Some(c) = self.chunk.take() {
                self.pos = c.end;
            }
            let els = &wp.ed_ref().doc.els;
            let Some(c) = next_chunk(els, self.pos, self.end) else {
                wp.ed().cursor = self.end.min(wp.ed_ref().doc.els.len());
                return self.finish(self.summary());
            };
            // (text after a [Speller/Grammatik:Off] code is not checked)
            let c = crate::wtools::proof_mask(els, c);
            if !c.text.chars().any(|ch| ch.is_alphabetic()) {
                self.chunk = Some(c);
                continue;
            }
            if c.start != self.skipped_at {
                self.skipped.clear();
                self.skipped_at = c.start;
            }
            let lang = lt_code(&para_lang(wp, &c));
            let text = c.text.clone();
            self.chunk = Some(c);
            let Some(lang) = lang else {
                self.unchecked += 1;
                continue;
            };
            if self.link.tx.send(Req { text, lang, off }).is_err() {
                return self.finish("ERROR: Grammar check stopped unexpectedly".into());
            }
            self.pending = true;
        }
    }

    /// Replace the current problem with `new` and go on.
    fn replace(&mut self, wp: &mut Wp, new: &str) {
        let (Some(f), Some(c)) = (self.cur.take(), self.chunk.take()) else { return };
        let e = wp.ed();
        let idx = &c.map[f.a.min(c.map.len())..f.b.min(c.map.len())];
        let at = c.map.get(f.a).copied().unwrap_or(c.end);
        let delta = replace_span(&mut e.doc.els, idx, &f.text, new, at);
        e.modified = true;
        e.relayout();
        self.replaced += 1;
        self.end = (self.end as isize + delta).max(0) as usize;
        // the paragraph as it is now; what LanguageTool found after the
        // replaced text moves with it, what overlapped it is dropped
        let c = chunk_of(&e.doc.els, c.start, (c.end as isize + delta).max(c.start as isize) as usize);
        let d = new.chars().count() as isize - (f.b - f.a) as isize;
        let old = std::mem::take(&mut self.queue);
        for mut q in old {
            if q.a >= f.b {
                q.a = (q.a as isize + d) as usize;
                q.b = (q.b as isize + d) as usize;
            } else if q.b > f.a {
                continue;
            }
            if chars(&c.text, q.a, q.b) == q.text {
                self.queue.push_back(q);
            }
        }
        self.chunk = Some(c);
        self.run(wp);
    }

    fn skip(&mut self, wp: &mut Wp, rule: bool) {
        if let Some(f) = self.cur.take() {
            if rule {
                SKIP.with(|s| s.borrow_mut().insert(f.m.rule.clone()));
            } else {
                self.skipped.push((f.m.rule, f.text));
            }
        }
        self.run(wp);
    }

    /// After 4 Edit: the paragraph is checked again.
    fn finish_edit(&mut self, wp: &mut Wp, len0: usize) {
        let e = wp.ed();
        e.ensure_layout();
        let delta = e.doc.els.len() as isize - len0 as isize;
        self.end = (self.end as isize + delta).max(0) as usize;
        if let Some(c) = self.chunk.take() {
            self.pos = c.start.min(e.doc.els.len());
        }
        self.cur = None;
        self.queue.clear();
        self.found = self.found.saturating_sub(1);
        self.st = St::Wait;
        self.run(wp);
    }

    fn stop(&mut self) {
        self.link.cancel.store(true, Ordering::Relaxed);
        self.pending = false;
        self.finish(self.summary());
    }
}

fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for w in s.split_whitespace() {
        let cur = out.last_mut().unwrap();
        let n = cur.chars().count();
        if n > 0 && n + 1 + w.chars().count() > width {
            out.push(w.to_string());
        } else {
            if n > 0 {
                cur.push(' ');
            }
            cur.push_str(w);
        }
    }
    out
}

impl Screen for Grammar {
    fn hides_reveal(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let quit = crate::spell::is_quit(i);
        match self.st.clone() {
            St::Wait => {
                if quit {
                    self.stop();
                } else {
                    self.run(wp);
                }
            }
            St::Problem => {
                let n = self.cur.as_ref().map(|f| f.m.repl.len().min(MAX_SUGGEST)).unwrap_or(0);
                let pick = |k: usize, s: &Grammar| s.cur.as_ref().and_then(|f| f.m.repl.get(k).cloned());
                match i {
                    Input::Char('1') => self.skip(wp, false),
                    Input::Char('2') => self.skip(wp, true),
                    Input::Char('3') => {
                        if let Some(r) = pick(0, self) {
                            self.replace(wp, &r);
                        }
                    }
                    Input::Char('4') | Input::Func(Func::Left | Func::Right) => {
                        if let (Some(f), Some(c)) = (&self.cur, &self.chunk) {
                            wp.ed().cursor = c.map.get(f.a).copied().unwrap_or(c.end);
                        }
                        self.st = St::Edit { len0: wp.ed_ref().doc.els.len() };
                    }
                    Input::Char('5') => self.st = St::Explain,
                    Input::Char(c) if c.is_ascii_alphabetic() => {
                        let k = (c.to_ascii_uppercase() as u8 - b'A') as usize;
                        if let Some(r) = pick(k, self).filter(|_| k < n) {
                            self.replace(wp, &r);
                        }
                    }
                    _ if quit => self.stop(),
                    _ => {}
                }
            }
            St::Explain => self.st = St::Problem,
            St::Edit { len0 } => match i {
                Input::Func(Func::Exit) | Input::Func(Func::Spell) => self.finish_edit(wp, len0),
                Input::Func(Func::Cancel | Func::Esc) if wp.ed_ref().block_anchor.is_none() => self.finish_edit(wp, len0),
                _ => {
                    wp.edit_input(i.clone());
                }
            },
            St::Done(_) => {
                wp.after_edit();
                return Outcome::Close;
            }
        }
        wp.ed().ensure_layout();
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let th = &wp.theme;
        let st = th.normal;
        let rows = g.rows;
        let row = rows - 1;
        let width = g.cols.saturating_sub(2).max(10);
        if let (St::Problem | St::Explain, Some(f), Some(c)) = (&self.st, &self.cur, &self.chunk) {
            let split = rows / 2;
            let hl = &c.map[f.a.min(c.map.len())..f.b.min(c.map.len())];
            let focus = hl.first().copied().unwrap_or(wp.ed_ref().cursor);
            crate::spell::draw_doc(wp, g, split, focus, hl);
            for r in split..rows {
                g.fill_row(r, 0, g.cols, ' ', st);
            }
            g.fill_row(split, 0, g.cols, '═', st);
            let mut r = split + 1;
            let mut line = |g: &mut Grid, t: &str, s: Style| {
                if r < rows - 1 {
                    g.text(1, r, t, s);
                    r += 1;
                }
            };
            if self.st == St::Explain {
                line(g, &format!("Rule:     {}", f.m.rule), th.bold);
                line(g, &format!("Category: {}", f.m.cat), st);
                for l in wrap(&f.m.desc, width) {
                    line(g, &l, st);
                }
                line(g, "", st);
                for l in wrap(&f.m.message, width) {
                    line(g, &l, st);
                }
                if !f.m.url.is_empty() {
                    line(g, &format!("More: {}", f.m.url), st);
                }
                crate::spell::bottom(wp, g, "Press any key to continue");
                g.cursor = None;
                return;
            }
            for l in wrap(&f.m.message, width).into_iter().take(3) {
                line(g, &l, th.bold);
            }
            r += 1;
            let colw = g.cols / 2;
            let first = r;
            for (k, w) in f.m.repl.iter().take(MAX_SUGGEST).enumerate() {
                let y = first + k / 2;
                if y >= rows - 1 {
                    break;
                }
                let x = (k % 2) * colw + 1;
                let c = g.text(x, y, &format!("{}.", (b'A' + k as u8) as char), th.bold);
                g.text(c + 1, y, &crate::spell::truncate(w, colw.saturating_sub(5)), st);
            }
            let menu = if f.m.repl.is_empty() {
                "Grammar: 1 Skip; 2 Skip Rule; 4 Edit; 5 Explain: 0"
            } else {
                "Grammar: 1 Skip; 2 Skip Rule; 3 Replace; 4 Edit; 5 Explain: 0"
            };
            let c = crate::spell::bottom(wp, g, menu);
            g.cursor = Some(((c - 1).min(g.cols - 1), row));
            return;
        }
        match &self.st {
            St::Edit { .. } => {
                // the editor's own cursor stays; only the status line changes
                g.fill_row(row, 0, g.cols, ' ', st);
                wp.press_line(g, row, "Grammar Edit:  Press Exit when done");
            }
            St::Done(m) => {
                // a long message gets the line above to itself
                let press = "Press any key to continue";
                if m.chars().count() + 2 + press.len() <= g.cols {
                    crate::spell::bottom(wp, g, &format!("{m}  {press}"));
                } else {
                    g.fill_row(row - 1, 0, g.cols, ' ', st);
                    g.text(0, row - 1, &crate::spell::truncate(m, g.cols), st);
                    crate::spell::bottom(wp, g, press);
                }
                g.cursor = None;
            }
            _ => {
                let note = self.link.note.lock().unwrap().clone();
                let what = if note.is_empty() { "Checking grammar".to_string() } else { note };
                crate::spell::bottom(wp, g, &format!("* {what} *   (Cancel to stop)"));
                g.cursor = None;
            }
        }
    }
}

fn begin(wp: &mut Wp, kind: Kind) -> Box<dyn Screen> {
    let mut s = Grammar::new(wp, kind);
    s.run(wp);
    Box::new(s)
}

/// The Grammar menu (from the Speller's menu, or Tools, Writing Tools).
pub fn menu(wp: &mut Wp) -> Box<dyn Screen> {
    if wp.ed_ref().block_anchor.is_some() {
        return begin(wp, Kind::Block);
    }
    MenuLine::new(&["~Page", "~Document"], |wp, k| Some(begin(wp, if k == 0 { Kind::Page } else { Kind::Doc }))).prefix("Grammar: ")
}

pub fn start(wp: &mut Wp) {
    let s = menu(wp);
    wp.push(s);
}

// =================================================================== tests

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    // ------------------------------------------------ a fake LanguageTool

    #[derive(Clone, Copy, PartialEq)]
    enum Mode {
        Normal,
        Chunked,
        Slow(u64),
        Status500,
        Malformed,
        /// knows only codes without a country, and no Italian
        Picky,
    }

    struct Fake {
        port: u16,
        /// (text, language, disabledRules) of every request
        log: Arc<Mutex<Vec<(String, String, String)>>>,
        stop: Arc<AtomicBool>,
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            let _ = TcpStream::connect(("127.0.0.1", self.port));
        }
    }

    fn unform(s: &str) -> String {
        let b = s.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i < b.len() {
            match b[i] {
                b'%' if i + 2 < b.len() => {
                    out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
                    i += 2;
                }
                b'+' => out.push(b' '),
                c => out.push(c),
            }
            i += 1;
        }
        String::from_utf8(out).unwrap()
    }

    fn jstr(s: &str) -> String {
        let mut o = String::from("\"");
        for c in s.chars() {
            match c {
                '"' => o.push_str("\\\""),
                '\\' => o.push_str("\\\\"),
                '\n' => o.push_str("\\n"),
                // everything else that is not ASCII as \u escapes, pairs included
                c if !c.is_ascii() => {
                    for u in c.encode_utf16(&mut [0; 2]) {
                        o.push_str(&format!("\\u{u:04x}"));
                    }
                }
                c => o.push(c),
            }
        }
        o.push('"');
        o
    }

    /// What the fake finds: (wrong, suggestions, rule, message).
    const RULES: &[(&str, &[&str], &str, &str)] = &[
        ("teh", &["the", "tea"], "TYPO_TEH", "Possible spelling mistake found."),
        ("a apple", &["an apple"], "EN_A_VS_AN", "Use \"an\" instead of 'a' before a vowel sound, e.g. 'an hour'."),
        ("very very", &["very"], "WORD_REPEAT", "Possible typo: you repeated a word."),
        ("wegen dem", &["wegen des"], "DE_CASE", "Nach «wegen» steht der Genitiv – größer geschrieben."),
        ("alot", &[], "NO_SUGGESTION", "This is not a word."),
        ("cafe", &["café 😀"], "ACCENT", "Did you mean the accented word?"),
    ];

    fn canned(text: &str, off: &str) -> String {
        let mut ms: Vec<(usize, String)> = Vec::new();
        for (wrong, repl, rule, msg) in RULES {
            if off.split(',').any(|r| r == *rule) {
                continue;
            }
            let mut from = 0;
            while let Some(k) = text[from..].find(wrong) {
                let at = from + k;
                from = at + wrong.len();
                let offset = text[..at].encode_utf16().count();
                let repl: Vec<String> = repl.iter().map(|r| format!("{{\"value\":{}}}", jstr(r))).collect();
                ms.push((
                    offset,
                    format!(
                        "{{\"message\":{},\"shortMessage\":\"Short\",\"replacements\":[{}],\"offset\":{offset},\"length\":{},\"context\":{{\"text\":\"x\",\"offset\":0,\"length\":1}},\"rule\":{{\"id\":\"{rule}\",\"description\":\"About {rule}\",\"issueType\":\"misspelling\",\"urls\":[{{\"value\":\"https://example.invalid/{rule}\"}}],\"category\":{{\"id\":\"C\",\"name\":\"Fake Category\"}}}},\"ignoreForIncompleteSentence\":false,\"contextForSureMatch\":0}}",
                        jstr(msg),
                        repl.join(","),
                        wrong.encode_utf16().count()
                    ),
                ));
            }
        }
        ms.sort();
        let ms: Vec<String> = ms.into_iter().map(|m| m.1).collect();
        format!("{{\"software\":{{\"name\":\"Fake\",\"apiVersion\":1,\"premium\":false}},\"language\":{{\"name\":\"X\",\"code\":\"x\"}},\"matches\":[{}]}}", ms.join(","))
    }

    fn fake(mode: Mode) -> Fake {
        let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = l.local_addr().unwrap().port();
        let log = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let (log2, stop2) = (log.clone(), stop.clone());
        std::thread::spawn(move || {
            for s in l.incoming() {
                if stop2.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(mut s) = s else { continue };
                let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = Vec::new();
                let mut tmp = [0u8; 4096];
                let body = loop {
                    if let Some(h) = find(&buf, b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..h]).to_ascii_lowercase();
                        let n: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).map(|v| v.trim().parse().unwrap()).unwrap_or(0);
                        if buf.len() >= h + 4 + n {
                            assert!(head.starts_with("post /v2/check http/1.1"), "{head}");
                            assert!(head.contains("content-type: application/x-www-form-urlencoded"));
                            break Some(String::from_utf8(buf[h + 4..h + 4 + n].to_vec()).unwrap());
                        }
                    }
                    match s.read(&mut tmp) {
                        Ok(0) | Err(_) => break None,
                        Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    }
                };
                // a bare connection (the "is it alive" probe) sends nothing
                let Some(body) = body else { continue };
                let mut f: HashMap<String, String> = HashMap::new();
                for kv in body.split('&') {
                    let (k, v) = kv.split_once('=').unwrap();
                    f.insert(k.to_string(), unform(v));
                }
                let (text, lang) = (f["text"].clone(), f["language"].clone());
                let off = f.get("disabledRules").cloned().unwrap_or_default();
                log2.lock().unwrap().push((text.clone(), lang.clone(), off.clone()));
                let json = canned(&text, &off);
                let plain = |code: &str, b: &str| format!("HTTP/1.1 {code}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{b}", b.len());
                let out = match mode {
                    Mode::Normal => plain("200 OK", &json),
                    Mode::Slow(ms) => {
                        std::thread::sleep(Duration::from_millis(ms));
                        plain("200 OK", &json)
                    }
                    Mode::Status500 => plain("500 Internal Server Error", "Error: Internal LanguageTool error\nsecond line"),
                    Mode::Malformed => plain("200 OK", "{\"matches\":[{\"message\":\"x\","),
                    Mode::Picky if lang.contains('-') || lang == "it" => {
                        plain("400 Bad Request", &format!("Error: '{lang}' is not a language code known to LanguageTool."))
                    }
                    Mode::Picky => plain("200 OK", &json),
                    Mode::Chunked => {
                        // in pieces that cut through the UTF-8 text, with a chunk extension
                        let b = json.as_bytes();
                        let mut o = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec();
                        for (k, piece) in b.chunks(7).enumerate() {
                            let ext = if k == 1 { ";x=y" } else { "" };
                            o.extend_from_slice(format!("{:x}{ext}\r\n", piece.len()).as_bytes());
                            o.extend_from_slice(piece);
                            o.extend_from_slice(b"\r\n");
                        }
                        o.extend_from_slice(b"0\r\n\r\n");
                        // sent in two parts, with a pause
                        let half = o.len() / 2;
                        let _ = s.write_all(&o[..half]);
                        let _ = s.flush();
                        std::thread::sleep(Duration::from_millis(30));
                        let _ = s.write_all(&o[half..]);
                        continue;
                    }
                };
                let _ = s.write_all(out.as_bytes());
            }
        });
        Fake { port, log, stop }
    }

    /// A port nothing listens on.
    fn dead_port() -> u16 {
        TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port()
    }

    fn conn(port: u16) -> Conn {
        Conn { port, connect: Duration::from_millis(1500), read: Duration::from_secs(10), start: Duration::from_secs(1) }
    }

    fn quick(port: u16, text: &str) -> Result<Vec<Match>, Fail> {
        check(&conn(port), text, "en-US", &[], &mut HashMap::new(), &AtomicBool::new(false))
    }

    // ---------------------------------------------------------- the parts

    #[test]
    fn json_reader() {
        let j = parse_json(r#" {"a":[1,-2.5e1,true,false,null,{}, []],"s":"q\"\\\/\n\u00e9\ud83d\ude00\u20ac é😀","o":{"k":"v"}} "#).unwrap();
        assert_eq!(j.get("a").unwrap().arr().len(), 7);
        assert_eq!(j.get("a").unwrap().arr()[1], Json::Num(-25.0));
        assert_eq!(j.get("s").unwrap().str(), "q\"\\/\né😀€ é😀");
        assert_eq!(j.get("o").unwrap().text("k"), "v");
        assert_eq!(j.get("nope"), None);
        // a lone surrogate does not break the reader
        assert_eq!(parse_json(r#""\ud83dx""#).unwrap().str(), "\u{fffd}x");
        for bad in ["", "{", "[1,]", "{\"a\":}", "{\"a\" 1}", "\"abc", "tru", "[1] x", "{\"a\":1,}", "\"\\q\"", "\"\\u12\""] {
            assert!(parse_json(bad).is_err(), "{bad}");
        }
        assert!(parse_json(&"[".repeat(500)).is_err());
    }

    #[test]
    fn matches_from_an_answer() {
        let ms = parse_matches(&canned("I saw teh cat and a apple.", "")).unwrap();
        assert_eq!(ms.len(), 2);
        assert_eq!((ms[0].offset, ms[0].length, ms[0].rule.as_str()), (6, 3, "TYPO_TEH"));
        assert_eq!(ms[0].repl, ["the", "tea"]);
        assert_eq!(ms[0].short, "Short");
        assert_eq!(ms[0].desc, "About TYPO_TEH");
        assert_eq!(ms[0].cat, "Fake Category");
        assert_eq!(ms[0].url, "https://example.invalid/TYPO_TEH");
        assert!(ms[1].message.starts_with("Use \"an\" instead of 'a'"));
        // fields that are missing are empty; a match without an offset is left out
        let ms = parse_matches(r#"{"matches":[{"offset":3,"length":2},{"message":"no place"},{"offset":-1,"length":2}]}"#).unwrap();
        assert_eq!(ms.len(), 1);
        assert_eq!(ms[0], Match { offset: 3, length: 2, ..Default::default() });
        assert!(parse_matches("{}").is_err());
        assert!(parse_matches("<html>").is_err());
    }

    #[test]
    fn form_encoding() {
        assert_eq!(form_encode("a b&c=d+e%/~-_.Z9"), "a%20b%26c%3Dd%2Be%25%2F~-_.Z9");
        assert_eq!(form_encode("é€😀\n"), "%C3%A9%E2%82%AC%F0%9F%98%80%0A");
        let s = "Größe & «Maß» = 100 % + 😀\t\"x\"";
        assert_eq!(unform(&form_encode(s)), s);
    }

    #[test]
    fn utf16_offsets() {
        let t = "Zoë 😀😀 saw teh café.";
        // LanguageTool counts 😀 as two
        let off = t[..t.find("teh").unwrap()].encode_utf16().count();
        assert_eq!(off, 13);
        let (a, b) = char_range(t, off, 3);
        assert_eq!(chars(t, a, b), "teh");
        assert_eq!(char_range(t, 4, 2), (4, 5), "one emoji");
        assert_eq!(char_range(t, 0, 3), (0, 3), "accented letters count once");
        assert_eq!(char_range("abc", 3, 0), (3, 3));
        assert_eq!(char_range("abc", 9, 5), (3, 3), "beyond the end");
        // an offset inside a pair moves on to the next character
        assert_eq!(char_range("😀a", 1, 1), (1, 1));
    }

    #[test]
    fn text_and_map() {
        let els = crate::ui::prompt_to_els("One [BOLD]bold[bold] word.[HRt][HRt]12 — 34[HRt][Tab]Two[HPg]Three");
        let c = next_chunk(&els, 0, els.len()).unwrap();
        assert_eq!(c.text, "One bold word.");
        assert_eq!(c.start, 0);
        assert!(matches!(els[c.end], El::Code(Code::HRt)));
        assert_eq!(c.map.len(), 14);
        assert_eq!(els[c.map[4]], El::Ch('b'));
        assert_eq!(c.map[4], 5, "the [BOLD] code is not in the text");
        // a paragraph without letters is passed over; a tab is white space
        let c2 = next_chunk(&els, c.end, els.len()).unwrap();
        assert_eq!(c2.text, "\tTwo");
        let c3 = next_chunk(&els, c2.end, els.len()).unwrap();
        assert_eq!(c3.text, "Three");
        assert_eq!(next_chunk(&els, c3.end, els.len()), None);
        // the range ends inside a paragraph
        assert_eq!(next_chunk(&els, 0, 3).unwrap().text, "One");
    }

    #[test]
    fn long_paragraphs_are_cut_at_a_space() {
        let els: Vec<El> = "word ".repeat(MAX_CHARS / 5 + 500).chars().map(El::Ch).collect();
        let c = next_chunk(&els, 0, els.len()).unwrap();
        assert_eq!(c.text.chars().count(), MAX_CHARS);
        assert!(c.text.ends_with(' '));
        let c2 = next_chunk(&els, c.end, els.len()).unwrap();
        assert_eq!(c2.text.chars().count(), 2500);
    }

    fn replaced(doc: &str, old: &str, new: &str) -> String {
        let mut els = crate::ui::prompt_to_els(doc);
        let c = chunk_of(&els, 0, els.len());
        let a = c.text.find(old).map(|b| c.text[..b].chars().count()).unwrap();
        let b = a + old.chars().count();
        let d = replace_span(&mut els, &c.map[a..b], old, new, c.end);
        assert_eq!(d, els.len() as isize - crate::ui::prompt_to_els(doc).len() as isize);
        crate::ui::els_to_prompt(&els)
    }

    #[test]
    fn replacing_keeps_codes() {
        assert_eq!(replaced("I saw teh cat", "teh", "the"), "I saw the cat");
        // a code inside the replaced text stays between its neighbours
        assert_eq!(replaced("saw t[BOLD]eh[bold] cat", "teh", "the"), "saw t[BOLD]he[bold] cat");
        // only what differs is touched: the bold word is not
        assert_eq!(replaced("ate a [BOLD]apple[bold] now", "a apple", "an apple"), "ate an [BOLD]apple[bold] now");
        assert_eq!(replaced("is [UND]very[und] [BOLD]very[bold] good", "very very", "very"), "is [UND]very[und][BOLD][bold] good");
        // longer, shorter, emptied, and with characters outside the BMP
        assert_eq!(replaced("a [BOLD]cafe[bold] b", "cafe", "café 😀"), "a [BOLD]café 😀[bold] b");
        assert_eq!(replaced("😀 [ITALC]wegen dem[italc] Regen", "wegen dem", "wegen des"), "😀 [ITALC]wegen des[italc] Regen");
        assert_eq!(replaced("one [BOLD]two[bold] three", "two ", ""), "one [BOLD][bold]three");
        assert_eq!(replaced("abc", "abc", "xyz12"), "xyz12");
        assert_eq!(replaced("abc", "abc", "abc"), "abc");
        // a tab inside the match is a code and stays
        assert_eq!(replaced("x[Tab]teh y", "\tteh", "\tthe"), "x[Tab]the y");
        // nothing to replace: the text goes in at the place
        let mut els = crate::ui::prompt_to_els("ab");
        assert_eq!(replace_span(&mut els, &[], "", ", ", 1), 2);
        assert_eq!(crate::ui::els_to_prompt(&els), "a, b");
    }

    #[test]
    fn language_codes() {
        for (l, c) in [("DE", "de-DE"), ("US", "en-US"), ("UK", "en-GB"), ("FR", "fr"), ("IT", "it"), ("ES", "es"), ("RU", "ru-RU"), ("AR", "ar")] {
            assert_eq!(lt_code(l).as_deref(), Some(c));
        }
        assert_eq!(lt_code("HE"), None);
        assert_eq!(lt_code("CJK"), None);
        assert_eq!(lt_code("??"), None);
    }

    #[test]
    fn settings_lines() {
        let mut c = Cfg::default();
        assert_eq!((c.port, c.timeout, c.dir.clone()), (8081, 60, None));
        assert!(c.load_kv("grammar_port", "8010"));
        assert!(c.load_kv("grammar_dir", r"C:\Tools\LanguageTool-6.4"));
        assert!(c.load_kv("grammar_rules_off", "WHITESPACE_RULE, EN_QUOTES,"));
        assert!(c.load_kv("grammar_timeout", "5"));
        assert!(!c.load_kv("colors", "x"));
        assert_eq!(c.rules_off, ["WHITESPACE_RULE", "EN_QUOTES"]);
        let s = crate::settings::Settings::parse(&c.save_kv());
        assert_eq!(s.grammar, c);
        assert!(s.text().contains("grammar_port=8010\n"));
        let mut d = Cfg::default();
        d.load_kv("grammar_port", "junk");
        assert_eq!(d.port, 8081);
    }

    #[test]
    fn finds_the_jar() {
        let dir = std::env::temp_dir().join(format!("bsw51-lt-{}", std::process::id()));
        let sub = dir.join("LanguageTool-6.4");
        std::fs::create_dir_all(&sub).unwrap();
        assert_eq!(find_jar(&dir), None);
        std::fs::write(sub.join(JAR), "x").unwrap();
        assert_eq!(find_jar(&dir), Some(sub.join(JAR)));
        assert_eq!(find_jar(&sub), Some(sub.join(JAR)));
        std::fs::write(dir.join(JAR), "x").unwrap();
        assert_eq!(find_jar(&dir), Some(dir.join(JAR)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ------------------------------------------------------ client ↔ fake

    #[test]
    fn http_answers() {
        let ok = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello";
        assert_eq!(parse_response(ok, false), Some(Ok((200, b"hello".to_vec()))));
        assert_eq!(parse_response(&ok[..ok.len() - 1], false), None);
        assert!(parse_response(&ok[..ok.len() - 1], true).unwrap().is_err());
        assert_eq!(parse_response(b"HTTP/1.1 200 OK\r\nConte", false), None);
        // no length: all there is when the connection closes
        assert_eq!(parse_response(b"HTTP/1.0 404 Not Found\r\n\r\nnope", false), None);
        assert_eq!(parse_response(b"HTTP/1.0 404 Not Found\r\n\r\nnope", true), Some(Ok((404, b"nope".to_vec()))));
        let ch = b"HTTP/1.1 200 OK\r\ntransfer-encoding: Chunked\r\n\r\n3\r\nhel\r\nA;n=1\r\nlo, world!\r\n0\r\n\r\n";
        assert_eq!(parse_response(ch, false), Some(Ok((200, b"hello, world!".to_vec()))));
        assert_eq!(parse_response(&ch[..ch.len() - 5], false), None);
        assert!(parse_response(b"garbage\r\n\r\n", false).unwrap().is_err());
    }

    #[test]
    fn checks_against_the_fake_server() {
        let f = fake(Mode::Normal);
        let text = "Zoë 😀 saw teh «cafe» & 100 % + a apple=?";
        let ms = quick(f.port, text).unwrap();
        assert_eq!(ms.iter().map(|m| m.rule.as_str()).collect::<Vec<_>>(), ["TYPO_TEH", "ACCENT", "EN_A_VS_AN"]);
        let (a, b) = char_range(text, ms[1].offset, ms[1].length);
        assert_eq!(chars(text, a, b), "cafe");
        assert_eq!(ms[1].repl, ["café 😀"]);
        // the text arrived as it was sent
        assert_eq!(f.log.lock().unwrap()[0], (text.to_string(), "en-US".to_string(), String::new()));
        // rules that are off are sent along
        let ms = check(&conn(f.port), text, "en-US", &["TYPO_TEH".into(), "X".into()], &mut HashMap::new(), &AtomicBool::new(false)).unwrap();
        assert_eq!(ms.len(), 2);
        assert_eq!(f.log.lock().unwrap()[1].2, "TYPO_TEH,X");
    }

    #[test]
    fn chunked_answer() {
        let f = fake(Mode::Chunked);
        let ms = quick(f.port, "Nach wegen dem Regen teh end").unwrap();
        assert_eq!(ms.len(), 2);
        assert_eq!(ms[0].message, "Nach «wegen» steht der Genitiv – größer geschrieben.");
    }

    #[test]
    fn server_trouble() {
        assert_eq!(quick(dead_port(), "teh"), Err(Fail::NoServer));
        let f = fake(Mode::Status500);
        assert_eq!(quick(f.port, "teh"), Err(Fail::Other("ERROR: LanguageTool: HTTP 500 Error: Internal LanguageTool error".into())));
        let f = fake(Mode::Malformed);
        let Err(Fail::Other(m)) = quick(f.port, "teh") else { panic!() };
        assert!(m.starts_with("ERROR: LanguageTool answer not understood"), "{m}");
    }

    #[test]
    fn slow_server_times_out_and_can_be_cancelled() {
        let f = fake(Mode::Slow(1500));
        let mut c = conn(f.port);
        c.read = Duration::from_millis(300);
        let t = Instant::now();
        let r = check(&c, "teh", "en-US", &[], &mut HashMap::new(), &AtomicBool::new(false));
        assert_eq!(r, Err(Fail::Other("ERROR: LanguageTool did not answer within 1 seconds".into())));
        assert!(t.elapsed() < Duration::from_millis(1200), "{:?}", t.elapsed());
        // Cancel does not wait for the time limit
        let f = fake(Mode::Slow(1500));
        let cancel = Arc::new(AtomicBool::new(false));
        let c2 = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            c2.store(true, Ordering::Relaxed);
        });
        let t = Instant::now();
        assert_eq!(check(&conn(f.port), "teh", "en-US", &[], &mut HashMap::new(), &cancel), Err(Fail::Cancelled));
        assert!(t.elapsed() < Duration::from_millis(1200), "{:?}", t.elapsed());
    }

    #[test]
    fn unknown_language_codes() {
        let f = fake(Mode::Picky);
        let mut known = HashMap::new();
        let no = AtomicBool::new(false);
        // de-DE is refused, de is taken — and remembered
        assert_eq!(check(&conn(f.port), "wegen dem", "de-DE", &[], &mut known, &no).unwrap().len(), 1);
        assert_eq!(known["de-DE"], Some("de".to_string()));
        assert_eq!(check(&conn(f.port), "wegen dem", "de-DE", &[], &mut known, &no).unwrap().len(), 1);
        let langs: Vec<String> = f.log.lock().unwrap().iter().map(|r| r.1.clone()).collect();
        assert_eq!(langs, ["de-DE", "de", "de"]);
        // a language LanguageTool does not have at all
        assert_eq!(check(&conn(f.port), "ciao", "it", &[], &mut known, &no), Err(Fail::Lang));
        assert_eq!(check(&conn(f.port), "ciao", "it", &[], &mut known, &no), Err(Fail::Lang));
        assert_eq!(f.log.lock().unwrap().len(), 4, "not asked twice");
    }

    #[test]
    fn no_server_and_no_folder() {
        let c = conn(dead_port());
        let (no, note) = (AtomicBool::new(false), Mutex::new(String::new()));
        assert_eq!(ensure_server(&c, None, &no, &note), Err(Fail::NoServer));
        // a folder without LanguageTool in it
        let dir = std::env::temp_dir().join(format!("bsw51-lt-empty-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let Err(Fail::Other(m)) = ensure_server(&c, Some(&dir), &no, &note) else { panic!() };
        assert!(m.starts_with("ERROR: languagetool-server.jar not found in "), "{m}");
        let _ = std::fs::remove_dir_all(&dir);
        // a server that is already there is used as it is
        let f = fake(Mode::Normal);
        assert_eq!(ensure_server(&conn(f.port), None, &no, &note), Ok(()));
    }

    // ------------------------------------------------------------ the UI

    fn typed(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn wp_with(port: u16, doc: &str) -> Wp {
        let mut wp = Wp::new(80, 25);
        wp.settings.grammar.port = port;
        wp.settings.grammar.timeout = 5;
        let e = wp.ed();
        e.doc.els = crate::ui::prompt_to_els(doc);
        e.cursor = 0;
        e.relayout();
        wp
    }

    fn screen(wp: &Wp) -> Vec<String> {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        (0..g.rows).map(|r| (0..g.cols).map(|c| g.get(c, r).unwrap().ch).filter(|&ch| ch != '\0').collect::<String>().trim_end().to_string()).collect()
    }

    fn last(wp: &Wp) -> String {
        screen(wp).pop().unwrap()
    }

    /// The message at the end of a check (on the line above when long).
    fn said(wp: &Wp) -> String {
        let s = screen(wp);
        let n = s.len();
        if s[n - 1] == "Press any key to continue" { s[n - 2].clone() } else { s[n - 1].trim_end_matches("  Press any key to continue").to_string() }
    }

    fn doc(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    /// The highlighted text on the screen.
    fn lit(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let b = wp.theme.block;
        let mut s = String::new();
        for r in 0..g.rows / 2 {
            for c in 0..g.cols {
                let x = g.get(c, r).unwrap();
                if x.fg == b.fg && x.bg == b.bg && x.flags == b.flags {
                    s.push(x.ch);
                }
            }
        }
        s
    }

    const MENU: &str = "Grammar: 1 Skip; 2 Skip Rule; 3 Replace; 4 Edit; 5 Explain: 0";

    #[test]
    fn whole_document_from_the_speller_menu() {
        let f = fake(Mode::Normal);
        let mut wp = wp_with(f.port, "I saw t[BOLD]eh[bold] cat. He ate a apple.[HRt]This is fine.[HRt][HRt]Now teh end 😀 teh.");
        wp.input(Input::Func(Func::Spell));
        assert!(screen(&wp)[23].contains("G Grammar"), "{:?}", screen(&wp)[23]);
        typed(&mut wp, "g");
        assert_eq!(last(&wp), "Grammar: 1 Page; 2 Document: 0");
        typed(&mut wp, "2");
        // the first problem: highlighted, explained, suggestions with letters
        assert_eq!(last(&wp), MENU);
        assert_eq!(lit(&wp), "teh");
        let s = screen(&wp).join("\n");
        assert!(s.contains("Possible spelling mistake found."), "{s}");
        assert!(s.contains("A. the") && s.contains("B. tea"), "{s}");
        typed(&mut wp, "5");
        let s = screen(&wp).join("\n");
        assert!(s.contains("Rule:     TYPO_TEH") && s.contains("Category: Fake Category") && s.contains("About TYPO_TEH"), "{s}");
        assert!(s.contains("More: https://example.invalid/TYPO_TEH"), "{s}");
        assert_eq!(last(&wp), "Press any key to continue");
        typed(&mut wp, "x");
        assert_eq!(last(&wp), MENU);
        // B: the second suggestion; the bold code stays where it was
        typed(&mut wp, "b");
        assert!(doc(&wp).starts_with("I saw t[BOLD]ea[bold] cat. He ate a apple.[HRt]"), "{}", doc(&wp));
        // the next one in the same paragraph is found where it now is
        assert_eq!(lit(&wp), "a apple");
        assert!(screen(&wp).join("\n").contains("Use \"an\" instead of 'a' before a vowel sound"));
        typed(&mut wp, "3");
        assert!(doc(&wp).starts_with("I saw t[BOLD]ea[bold] cat. He ate an apple.[HRt]This"), "{}", doc(&wp));
        // third paragraph (the empty one and the good one need nothing)
        assert_eq!(lit(&wp), "teh");
        typed(&mut wp, "1");
        assert_eq!(lit(&wp), "teh");
        typed(&mut wp, "a");
        assert_eq!(last(&wp), "Grammar: 4 found, 3 replaced  Press any key to continue");
        typed(&mut wp, "x");
        assert!(wp.screens.is_empty());
        assert_eq!(doc(&wp), "I saw t[BOLD]ea[bold] cat. He ate an apple.[HRt]This is fine.[HRt][HRt]Now teh end 😀 the.");
        assert!(wp.ed_ref().modified);
        let log = f.log.lock().unwrap();
        let texts: Vec<&str> = log.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(texts, ["I saw teh cat. He ate a apple.", "This is fine.", "Now teh end 😀 teh."]);
        assert!(log.iter().all(|r| r.1 == "en-US"), "{log:?}");
    }

    #[test]
    fn skip_rule_is_remembered_for_the_session() {
        let f = fake(Mode::Normal);
        let mut wp = wp_with(f.port, "One teh.[HRt]Two teh and a apple.[HRt]Three teh.");
        start(&mut wp);
        typed(&mut wp, "d");
        assert_eq!(lit(&wp), "teh");
        typed(&mut wp, "2");
        // no more "teh"; the other rule still reports
        assert_eq!(lit(&wp), "a apple");
        typed(&mut wp, "1");
        assert_eq!(last(&wp), "Grammar: 2 found, 0 replaced  Press any key to continue");
        typed(&mut wp, "x");
        // the next check does not ask for the rule at all
        start(&mut wp);
        typed(&mut wp, "2");
        assert_eq!(lit(&wp), "a apple");
        wp.input(Input::Func(Func::Cancel));
        assert_eq!(last(&wp), "Grammar: 1 found, 0 replaced  Press any key to continue");
        let log = f.log.lock().unwrap();
        assert_eq!(log[0].2, "");
        assert!(log[1..].iter().all(|r| r.2 == "TYPO_TEH"), "{log:?}");
        assert_eq!(doc(&wp), "One teh.[HRt]Two teh and a apple.[HRt]Three teh.");
    }

    #[test]
    fn rules_switched_off_in_the_settings() {
        let f = fake(Mode::Normal);
        let mut wp = wp_with(f.port, "One teh and a apple.");
        wp.settings.grammar.rules_off = vec!["EN_A_VS_AN".into()];
        start(&mut wp);
        typed(&mut wp, "2");
        assert_eq!(lit(&wp), "teh");
        typed(&mut wp, "1");
        assert_eq!(last(&wp), "Grammar: 1 found, 0 replaced  Press any key to continue");
        assert_eq!(f.log.lock().unwrap()[0].2, "EN_A_VS_AN");
    }

    #[test]
    fn edit_checks_the_paragraph_again() {
        let f = fake(Mode::Normal);
        let mut wp = wp_with(f.port, "First.[HRt]It is alot and teh end.[HRt]Last teh.");
        start(&mut wp);
        typed(&mut wp, "2");
        // nothing to suggest: no Replace
        assert_eq!(last(&wp), "Grammar: 1 Skip; 2 Skip Rule; 4 Edit; 5 Explain: 0");
        assert_eq!(lit(&wp), "alot");
        typed(&mut wp, "3");
        typed(&mut wp, "a");
        assert_eq!(lit(&wp), "alot", "no suggestion to pick");
        typed(&mut wp, "4");
        assert_eq!(last(&wp), "Grammar Edit:  Press Exit when done");
        // the cursor is on the problem: delete it, type something else
        for _ in 0..4 {
            wp.input(Input::Func(Func::Del));
        }
        typed(&mut wp, "much, very very much");
        wp.input(Input::Func(Func::Exit));
        assert_eq!(lit(&wp), "very very");
        typed(&mut wp, "a");
        assert_eq!(lit(&wp), "teh");
        typed(&mut wp, "a");
        assert_eq!(lit(&wp), "teh");
        typed(&mut wp, "a");
        assert_eq!(doc(&wp), "First.[HRt]It is much, very much and the end.[HRt]Last the.");
        assert_eq!(last(&wp), "Grammar: 3 found, 3 replaced  Press any key to continue");
        // a problem skipped before the edit does not come back after it
        let mut wp = wp_with(f.port, "Some teh and alot.");
        start(&mut wp);
        typed(&mut wp, "21");
        assert_eq!(lit(&wp), "alot");
        typed(&mut wp, "4");
        for _ in 0..4 {
            wp.input(Input::Func(Func::Del));
        }
        typed(&mut wp, "a lot");
        wp.input(Input::Func(Func::Exit));
        assert_eq!(last(&wp), "Grammar: 1 found, 0 replaced  Press any key to continue");
        assert_eq!(doc(&wp), "Some teh and a lot.");
    }

    #[test]
    fn block_and_page() {
        let f = fake(Mode::Normal);
        let text = "One teh.[HRt]Two teh.[HPg]Three teh.[HRt]Four teh.";
        let mut wp = wp_with(f.port, text);
        // a block from "Two" to the end of its paragraph
        let e = wp.ed();
        e.block_anchor = Some(9);
        e.cursor = 17;
        start(&mut wp);
        assert_eq!(lit(&wp), "teh");
        typed(&mut wp, "a");
        assert_eq!(last(&wp), "Grammar: 1 found, 1 replaced  Press any key to continue");
        typed(&mut wp, "x");
        assert_eq!(doc(&wp), "One teh.[HRt]Two the.[HPg]Three teh.[HRt]Four teh.");
        assert!(wp.ed_ref().block_anchor.is_none());
        assert_eq!(f.log.lock().unwrap().len(), 1);
        // the page with the cursor: the second one
        let n = wp.ed_ref().doc.els.len();
        wp.ed().cursor = n;
        start(&mut wp);
        typed(&mut wp, "1");
        typed(&mut wp, "aa");
        assert_eq!(last(&wp), "Grammar: 2 found, 2 replaced  Press any key to continue");
        assert_eq!(doc(&wp), "One teh.[HRt]Two the.[HPg]Three the.[HRt]Four the.");
    }

    #[test]
    fn chunked_answers_in_the_ui() {
        let f = fake(Mode::Chunked);
        let mut wp = wp_with(f.port, "Zoë 😀😀 saw teh «cafe».[HRt]Fine.");
        start(&mut wp);
        typed(&mut wp, "2");
        assert_eq!(lit(&wp), "teh");
        typed(&mut wp, "a");
        assert_eq!(lit(&wp), "cafe");
        typed(&mut wp, "a");
        assert_eq!(doc(&wp), "Zoë 😀😀 saw the «café 😀».[HRt]Fine.");
        assert_eq!(last(&wp), "Grammar: 2 found, 2 replaced  Press any key to continue");
    }

    #[test]
    fn what_is_needed_is_said_when_nothing_answers() {
        let mut wp = wp_with(dead_port(), "One teh.");
        let port = wp.settings.grammar.port;
        wp.input(Input::Func(Func::Spell));
        typed(&mut wp, "g2");
        assert_eq!(said(&wp), format!("ERROR: No LanguageTool on port {port} (Setup, Location of Files, G; see manual)"));
        typed(&mut wp, "x");
        assert!(wp.screens.is_empty());
        assert_eq!(doc(&wp), "One teh.");
        // with a folder that has no LanguageTool in it
        let dir = std::env::temp_dir().join(format!("bsw51-lt-ui-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        wp.settings.grammar.dir = Some(dir.clone());
        start(&mut wp);
        typed(&mut wp, "2");
        assert!(said(&wp).starts_with("ERROR: languagetool-server.jar not found in "), "{}", said(&wp));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn server_errors_end_the_check() {
        for (mode, want) in [(Mode::Status500, "ERROR: LanguageTool: HTTP 500 Error: Internal"), (Mode::Malformed, "ERROR: LanguageTool answer not understood"), (Mode::Slow(2500), "ERROR: LanguageTool did not answer within 1 seconds")] {
            let f = fake(mode);
            let mut wp = wp_with(f.port, "One teh.[HRt]Two teh.");
            wp.settings.grammar.timeout = 1;
            start(&mut wp);
            typed(&mut wp, "2");
            assert!(said(&wp).starts_with(want), "{}", said(&wp));
            typed(&mut wp, "x");
            assert!(wp.screens.is_empty());
            assert_eq!(doc(&wp), "One teh.[HRt]Two teh.");
            assert_eq!(f.log.lock().unwrap().len(), 1, "no second try");
        }
    }

    #[test]
    fn paragraphs_in_a_language_languagetool_lacks_are_counted() {
        let f = fake(Mode::Picky);
        let mut wp = wp_with(f.port, "Some teh here.[HRt]שלום עולם[HRt]More teh.");
        start(&mut wp);
        typed(&mut wp, "2");
        assert_eq!(lit(&wp), "teh");
        typed(&mut wp, "a");
        typed(&mut wp, "a");
        assert_eq!(said(&wp), "Grammar: 2 found, 2 replaced; 1 paragraph not checked (language)");
        // en-US was refused once, then "en" was used
        let langs: Vec<String> = f.log.lock().unwrap().iter().map(|r| r.1.clone()).collect();
        assert_eq!(langs, ["en-US", "en", "en"]);
    }

    #[test]
    fn the_window_waits_in_the_background_and_cancel_stops() {
        ASYNC.set(true);
        let f = fake(Mode::Slow(400));
        let mut wp = wp_with(f.port, "One teh.[HRt]Two.");
        start(&mut wp);
        typed(&mut wp, "2");
        assert_eq!(last(&wp), "* Checking grammar *   (Cancel to stop)");
        // the event loop goes round until the answer is there
        let t = Instant::now();
        while last(&wp).starts_with('*') {
            assert!(crate::pump(&mut wp), "the loop is kept awake");
            assert!(t.elapsed() < Duration::from_secs(10));
        }
        assert_eq!(lit(&wp), "teh");
        assert!(!crate::pump(&mut wp));
        typed(&mut wp, "a");
        // waiting again for the second paragraph: Cancel
        assert_eq!(last(&wp), "* Checking grammar *   (Cancel to stop)");
        let t = Instant::now();
        wp.input(Input::Func(Func::Cancel));
        assert!(t.elapsed() < Duration::from_millis(300));
        assert_eq!(last(&wp), "Grammar: 1 found, 1 replaced  Press any key to continue");
        assert!(!crate::pump(&mut wp));
        typed(&mut wp, "x");
        assert!(wp.screens.is_empty());
        assert_eq!(doc(&wp), "One the.[HRt]Two.");
        // typing goes to the document again
        typed(&mut wp, "!");
        assert!(doc(&wp).contains('!'));
        ASYNC.set(false);
    }
}
