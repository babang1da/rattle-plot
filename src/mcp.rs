// MCP server over stdio (newline-delimited JSON-RPC 2.0). Tools: plot_render, plot_spec.
use crate::json::{self, esc, J};
use crate::scene::{self, Fonts};
use crate::{engine, png, spec, summary};
use std::io::{BufRead, Write};

const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(d: &[u8]) -> String {
    let mut o = String::with_capacity(d.len() / 3 * 4 + 4);
    for c in d.chunks(3) {
        let n = ((c[0] as u32) << 16) | ((*c.get(1).unwrap_or(&0) as u32) << 8) | (*c.get(2).unwrap_or(&0) as u32);
        o.push(B64[(n >> 18) as usize & 63] as char);
        o.push(B64[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    o
}

const TOOLS: &str = r#"[{"name":"plot_render","description":"Render a chart from a plot spec (line-per-element DSL or JSON) to PNG or SVG. Returns the image, the list of `warning: ...; fix: ...` checks, and a JSON summary (ranges, point counts, outliers) so you can verify the chart without looking at it. Call plot_spec first if you do not know the language.","inputSchema":{"type":"object","properties":{"spec":{"type":"string","description":"The chart spec text."},"csv":{"type":"string","description":"Optional CSV text (header row first). Used when the spec has no `data` line, or says `data -`."},"output":{"type":"string","description":"Optional file path to write (.png or .svg)."},"format":{"type":"string","enum":["png","svg"],"description":"png (default) returns an image; svg returns the SVG text."},"theme":{"type":"string","enum":["light","dark","paper"]},"scale":{"type":"number","description":"PNG pixel ratio, 0.5 to 4."}},"required":["spec"]}},{"name":"plot_spec","description":"Print the plot chart language (about 800 tokens).","inputSchema":{"type":"object","properties":{}}}]"#;

fn reply(id: &str, result: &str) { let mut o = std::io::stdout(); let _ = writeln!(o, "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", id, result); let _ = o.flush(); }
fn reply_err(id: &str, code: i32, msg: &str) { let mut o = std::io::stdout(); let _ = writeln!(o, "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":{},\"message\":{}}}}}", id, code, esc(msg)); let _ = o.flush(); }

fn id_of(m: &J) -> String {
    match m.get("id") { Some(J::Num(n)) => json::num(*n), Some(J::Str(s)) => esc(s), _ => "null".to_string() }
}

fn tool_text(text: &str, is_err: bool) -> String { format!("{{\"content\":[{{\"type\":\"text\",\"text\":{}}}],\"isError\":{}}}", esc(text), is_err) }

fn call_render(a: &J, fonts: &Fonts) -> String {
    let text = a.get("spec").and_then(|s| s.as_str()).unwrap_or("");
    if text.is_empty() { return tool_text("error: `spec` is required; fix: pass the chart spec text (call plot_spec for the language)", true); }
    let csv = a.get("csv").and_then(|s| s.as_str()).map(|s| s.to_string());
    let theme = a.get("theme").and_then(|s| s.as_str()).map(|s| s.to_string());
    let scale = a.get("scale").and_then(|s| s.as_f64());
    let svg = a.get("format").and_then(|s| s.as_str()) == Some("svg") || a.get("output").and_then(|s| s.as_str()).map(|p| p.ends_with(".svg")).unwrap_or(false);
    let mut reader = |p: &str| -> Option<String> {
        if p == "-" { return csv.clone(); }
        std::fs::read_to_string(p).ok().or_else(|| csv.clone().filter(|_| false))
    };
    // csv without any data line: wrap it as a default table
    let spec_text = if csv.is_some() && !text.contains("data ") && !text.trim_start().starts_with('{') && !text.contains("\ncsv") {
        format!("data -\n{}", text)
    } else { text.to_string() };
    match engine::compile(&spec_text, theme.as_deref(), scale, &mut reader, fonts) {
        Err(ds) => tool_text(&ds.iter().map(|d| d.render("spec")).collect::<Vec<_>>().join("\n"), true),
        Ok(c) => {
            let (bytes, px) = if svg { (scene::render_svg(&c.out.scene, fonts).into_bytes(), (c.spec.w, c.spec.h)) } else {
                let (w, h, rgb) = scene::render_png(&c.out.scene, fonts, c.spec.scale);
                (png::encode_rgb(w, h, &rgb), (w, h))
            };
            let out = a.get("output").and_then(|s| s.as_str()).unwrap_or("");
            let mut note = String::new();
            if !out.is_empty() { match std::fs::write(out, &bytes) { Ok(_) => note = format!("wrote {}\n", out), Err(_) => note = format!("error: cannot write {}\n", out) } }
            let mut report = note;
            for d in c.diags.iter() { report.push_str(&d.render("spec")); report.push('\n'); }
            report.push_str(&summary::summary_json(out, bytes.len(), px, &c.spec, &c.model, &c.out, &c.diags));
            if svg {
                format!("{{\"content\":[{{\"type\":\"text\",\"text\":{}}},{{\"type\":\"text\",\"text\":{}}}],\"isError\":false}}", esc(&report), esc(&String::from_utf8_lossy(&bytes)))
            } else {
                format!("{{\"content\":[{{\"type\":\"image\",\"data\":\"{}\",\"mimeType\":\"image/png\"}},{{\"type\":\"text\",\"text\":{}}}],\"isError\":false}}", base64(&bytes), esc(&report))
            }
        }
    }
}

pub fn serve() -> i32 {
    let fonts = Fonts::load();
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = match line { Ok(l) => l, Err(_) => break };
        if line.trim().is_empty() { continue; }
        let m = match json::parse(&line) { Ok(m) => m, Err(_) => { reply_err("null", -32700, "parse error"); continue; } };
        let id = id_of(&m);
        let method = m.get("method").and_then(|s| s.as_str()).unwrap_or("");
        let has_id = m.get("id").is_some();
        match method {
            "initialize" => {
                let pv = m.get("params").and_then(|p| p.get("protocolVersion")).and_then(|v| v.as_str()).unwrap_or("2024-11-05");
                reply(&id, &format!("{{\"protocolVersion\":{},\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"plot\",\"version\":\"{}\"}}}}", esc(pv), crate::VERSION));
            }
            "ping" => reply(&id, "{}"),
            "tools/list" => reply(&id, &format!("{{\"tools\":{}}}", TOOLS)),
            "tools/call" => {
                let p = m.get("params");
                let name = p.and_then(|p| p.get("name")).and_then(|s| s.as_str()).unwrap_or("");
                let empty = J::Obj(vec![]);
                let args = p.and_then(|p| p.get("arguments")).unwrap_or(&empty);
                match name {
                    "plot_render" => reply(&id, &call_render(args, &fonts)),
                    "plot_spec" => reply(&id, &tool_text(crate::langspec::SPEC, false)),
                    _ => reply_err(&id, -32602, &format!("unknown tool {}", name)),
                }
            }
            _ => { if has_id { reply_err(&id, -32601, &format!("method not found: {}", method)); } }
        }
    }
    let _ = spec::THEMES;
    0
}
