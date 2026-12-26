use std::io::Cursor;

use wasm_bindgen::prelude::*;

use crate::{build_mode, tr_stream};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Translates, deletes, or squeezes characters using POSIX `tr` syntax.
#[wasm_bindgen]
pub fn run_tr(input: &str, set1: &str, set2: &str, delete: bool, squeeze: bool) -> String {
    let set2_opt = if set2.is_empty() { None } else { Some(set2) };
    let mode = match build_mode(delete, squeeze, set1, set2_opt) {
        Ok(m) => m,
        Err(e) => {
            return format!("{\"ok\":false,\"error\":\"{}\"}", escape_json(&e));
        }
    };
    let mut out = Vec::new();
    let _ = tr_stream(Cursor::new(input.as_bytes()), &mut out, &mode);
    let output = String::from_utf8_lossy(&out);
    format!(
        "{\"ok\":true,\"output\":\"{}\"}",
        escape_json(&output)
    )
}
