//! Minimal JSON helpers (stdlib only): number/string extraction and escaping.
pub fn num(body: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = body.find(&pat)? + pat.len();
    let rest = body[i..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '.' | 'e' | 'E' | '+'))).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
pub fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
