//! Машиночитаемая трасса обмена (JSONL, одна строка — одно событие).
//!
//! Формат описан в `docs/WIRE-TRACE-FORMAT.md` и версионирован полем `v`.
//! Назначение — отвечать на вопросы реестра (`docs/PROTOCOL-ERRATA-AND-OPEN-QUESTIONS.md`)
//! по одному прогону, не читая код. Трасса включается переменной окружения
//! `AIRPLAY_TRACE=<путь>`; без неё все вызовы — no-op.
//!
//! Тела запросов и ответов **не логируются**: только длина и 64-битный
//! отпечаток FNV-1a для корреляции. Отпечаток не криптографический и не
//! доказывает содержимое. Заголовки проходят через белый список: значения
//! сохраняются только для безопасных полей, остальные либо не пишутся, либо
//! помечаются `present`.
//!
//! Один и тот же формат пишут ядро и Windows-приложение: там модуль
//! продублирован, потому что приложение закреплено на другой ревизии ядра.

use std::borrow::Cow;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use rtsp::{Headers, Request, Response};

/// Версия формата строки.
pub const VERSION: u64 = 1;

/// Значение поля события.
#[derive(Debug, Clone, PartialEq)]
pub enum Val<'a> {
    Str(Cow<'a, str>),
    U64(u64),
    I64(i64),
    F64(f64),
    Bool(bool),
    Null,
}

impl<'a> Val<'a> {
    /// Строковое значение из заимствованной или владеемой строки.
    pub fn str(value: impl Into<Cow<'a, str>>) -> Self {
        Val::Str(value.into())
    }

    fn render(&self) -> String {
        match self {
            Val::Str(s) => quote(s),
            Val::U64(n) => n.to_string(),
            Val::I64(n) => n.to_string(),
            Val::F64(v) => {
                if v.is_finite() {
                    // Три знака достаточно для миллисекунд и смещений;
                    // без экспоненты, чтобы строка читалась глазами.
                    format!("{v:.3}")
                } else {
                    "null".to_string()
                }
            }
            Val::Bool(b) => b.to_string(),
            Val::Null => "null".to_string(),
        }
    }
}

struct Tracer {
    file: Mutex<File>,
    seq: AtomicU64,
    start: Instant,
}

static TRACER: OnceLock<Option<Tracer>> = OnceLock::new();

/// Включена ли трасса (`AIRPLAY_TRACE` задан и файл открылся).
pub fn enabled() -> bool {
    tracer().is_some()
}

fn tracer() -> Option<&'static Tracer> {
    TRACER
        .get_or_init(|| {
            let path = std::env::var_os("AIRPLAY_TRACE")?;
            if path.is_empty() {
                return None;
            }
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .map_err(|e| {
                    tracing::warn!(error = %e, "AIRPLAY_TRACE: файл не открылся, трасса выключена");
                    e
                })
                .ok()?;
            Some(Tracer {
                file: Mutex::new(file),
                seq: AtomicU64::new(0),
                start: Instant::now(),
            })
        })
        .as_ref()
}

/// Записывает событие. Ошибки записи не влияют на протокол.
pub fn emit(src: &str, ev: &str, sess: Option<u64>, fields: &[(&str, Val<'_>)]) {
    let Some(t) = tracer() else {
        return;
    };
    let seq = t.seq.fetch_add(1, Ordering::Relaxed);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let up_us = t.start.elapsed().as_micros() as u64;
    let line = render(VERSION, seq, ts, up_us, src, ev, sess, fields);
    if let Ok(mut file) = t.file.lock() {
        let _ = file.write_all(line.as_bytes());
        let _ = file.write_all(b"\n");
        let _ = file.flush();
    }
}

/// Формирует строку события. Отделена от записи ради тестов и общей фикстуры.
pub fn render(
    version: u64,
    seq: u64,
    ts_ms: u64,
    up_us: u64,
    src: &str,
    ev: &str,
    sess: Option<u64>,
    fields: &[(&str, Val<'_>)],
) -> String {
    let mut out = String::with_capacity(160);
    out.push_str("{\"v\":");
    out.push_str(&version.to_string());
    out.push_str(",\"seq\":");
    out.push_str(&seq.to_string());
    out.push_str(",\"ts\":");
    out.push_str(&ts_ms.to_string());
    out.push_str(",\"up_ms\":");
    out.push_str(&format!("{:.3}", up_us as f64 / 1000.0));
    out.push_str(",\"src\":");
    out.push_str(&quote(src));
    out.push_str(",\"ev\":");
    out.push_str(&quote(ev));
    out.push_str(",\"sess\":");
    match sess {
        Some(id) => out.push_str(&id.to_string()),
        None => out.push_str("null"),
    }
    out.push_str(",\"f\":{");
    for (i, (key, value)) in fields.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&quote(key));
        out.push(':');
        out.push_str(&value.render());
    }
    out.push_str("}}");
    out
}

fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// FNV-1a 64: стабильный отпечаток тела для корреляции, не хеш безопасности.
pub fn digest(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn hex_digest(bytes: &[u8]) -> String {
    format!("{:016x}", digest(bytes))
}

/// Заголовки в трассу: значения только для безопасных ключей.
///
/// Ключи сопряжения и идентичности (`Authorization`, `Apple-Challenge`,
/// `Apple-Response`, `X-Apple-HKP`, `X-Apple-Session-ID` и подобные) не
/// пишутся вовсе: их наличие видно по методу и статусу, а значения
/// бесполезны для вопросов реестра.
pub fn trace_headers(headers: &Headers) -> Vec<(String, Val<'static>)> {
    const VALUE_OK: &[&str] = &[
        "content-type",
        "content-length",
        "cseq",
        "protocolversion",
        "x-apple-protocolversion",
        "x-apple-et",
        "audio-latency",
        "public",
        "server",
        "rtp-info",
    ];
    const HIDDEN: &[&str] = &[
        "authorization",
        "apple-challenge",
        "apple-response",
        "cookie",
        "set-cookie",
        "x-apple-hkp",
        "x-apple-cloudkx",
        "x-apple-session-id",
        "x-apple-streamid",
        "x-apple-deviceid",
        "x-apple-client-instance",
    ];
    let mut out = Vec::new();
    for (key, value) in headers.iter() {
        let lower = key.to_ascii_lowercase();
        if HIDDEN.contains(&lower.as_str()) {
            continue;
        }
        if VALUE_OK.contains(&lower.as_str()) {
            out.push((format!("h.{lower}"), Val::Str(Cow::Owned(value.to_string()))));
        } else if out.len() < 16 {
            out.push((format!("h.{lower}"), Val::str("present")));
        }
    }
    out
}

fn body_fields(body: &[u8]) -> Vec<(String, Val<'static>)> {
    vec![
        ("body_len".to_string(), Val::U64(body.len() as u64)),
        ("body".to_string(), Val::str(hex_digest(body))),
    ]
}

/// Событие `rtsp.request`: метод, путь, отпечаток тела, безопасные заголовки.
pub fn request(src: &str, req: &Request, peer: &str) {
    if !enabled() {
        return;
    }
    let mut fields: Vec<(String, Val<'static>)> = vec![
        ("method".to_string(), Val::str(req.method.clone())),
        ("path".to_string(), Val::str(req.path().to_string())),
        ("peer".to_string(), Val::str(peer.to_string())),
    ];
    fields.extend(trace_headers(&req.headers));
    fields.extend(body_fields(&req.body));
    let borrowed: Vec<(&str, Val<'_>)> = fields
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    emit(src, "rtsp.request", None, &borrowed);
}

/// Событие `rtsp.response`: статус, длительность обработки, отпечаток тела.
pub fn response(src: &str, req: &Request, resp: &Response, elapsed: std::time::Duration) {
    if !enabled() {
        return;
    }
    let mut fields: Vec<(String, Val<'static>)> = vec![
        ("method".to_string(), Val::str(req.method.clone())),
        ("path".to_string(), Val::str(req.path().to_string())),
        ("status".to_string(), Val::U64(resp.status as u64)),
        (
            "dur_us".to_string(),
            Val::U64(elapsed.as_micros().min(u64::MAX as u128) as u64),
        ),
    ];
    fields.extend(trace_headers(&resp.headers));
    fields.extend(body_fields(&resp.body));
    let borrowed: Vec<(&str, Val<'_>)> = fields
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    emit(src, "rtsp.response", None, &borrowed);
}

/// Событие перехода состояния сессии.
pub fn state(src: &str, sess: Option<u64>, from: &str, to: &str, reason: &str) {
    emit(
        src,
        "session.state",
        sess,
        &[
            ("from", Val::str(from)),
            ("to", Val::str(to)),
            ("reason", Val::str(reason)),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_line_is_stable() {
        // Эта же строка проверяется в Windows-приложении: формат один.
        let line = render(
            1,
            0,
            1_764_752_400_123,
            12_500,
            "core",
            "rtsp.request",
            None,
            &[
                ("method", Val::str("GET")),
                ("path", Val::str("/info")),
                ("peer", Val::str("127.0.0.1")),
                ("body_len", Val::U64(0)),
                ("body", Val::str("cbf29ce484222325")),
            ],
        );
        assert_eq!(
            line,
            "{\"v\":1,\"seq\":0,\"ts\":1764752400123,\"up_ms\":12.500,\"src\":\"core\",\
             \"ev\":\"rtsp.request\",\"sess\":null,\"f\":{\"method\":\"GET\",\"path\":\"/info\",\
             \"peer\":\"127.0.0.1\",\"body_len\":0,\"body\":\"cbf29ce484222325\"}}"
        );
    }

    #[test]
    fn digest_is_fnv1a_of_empty_and_text() {
        assert_eq!(digest(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(hex_digest(b""), "cbf29ce484222325");
        assert_ne!(digest(b"a"), digest(b"b"));
    }

    #[test]
    fn strings_are_escaped() {
        let line = render(
            1,
            3,
            1,
            0,
            "core",
            "ev",
            Some(7),
            &[("where", Val::str("a\"b\\c\n"))],
        );
        assert!(line.contains("\"where\":\"a\\\"b\\\\c\\n\""));
        assert!(line.contains("\"sess\":7"));
    }

    #[test]
    fn secrets_and_bodies_stay_out() {
        let mut req = Request::new("POST", "rtsp://x/", "RTSP/1.0");
        req.headers.insert("Authorization", "Basic secret");
        req.headers.insert("Apple-Challenge", "AAAA");
        req.headers.insert("X-Apple-ProtocolVersion", "1");
        req.headers.insert("X-Apple-Session-ID", "1234");
        req.body = b"a=rsaaeskey:AAAA".to_vec();
        let text: Vec<String> = trace_headers(&req.headers)
            .iter()
            .map(|(k, v)| format!("{k}={}", v.render()))
            .collect();
        assert!(!text.iter().any(|t| t.contains("secret")));
        assert!(!text.iter().any(|t| t.starts_with("authorization")));
        assert!(!text.iter().any(|t| t.starts_with("apple-challenge")));
        assert!(!text.iter().any(|t| t.starts_with("x-apple-session-id")));
        assert!(text.iter().any(|t| t == "h.x-apple-protocolversion=\"1\""));
        let body = body_fields(&req.body);
        assert_eq!(body[0], ("body_len".to_string(), Val::U64(16)));
        assert!(!format!("{body:?}").contains("rsaaeskey"));
    }
}
