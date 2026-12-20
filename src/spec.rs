// Chart spec: the line-per-element DSL, JSON input and CSV tables. Errors carry line, column and a fix.
use crate::json::{self, J};

pub struct Diag { pub level: u8, pub line: usize, pub col: usize, pub msg: String, pub fix: String }
// level: 0 error, 1 warning, 2 note

impl Diag {
    pub fn err(line: usize, col: usize, msg: &str, fix: &str) -> Diag { Diag { level: 0, line, col, msg: msg.to_string(), fix: fix.to_string() } }
    pub fn warn(line: usize, col: usize, msg: &str, fix: &str) -> Diag { Diag { level: 1, line, col, msg: msg.to_string(), fix: fix.to_string() } }
    pub fn note(msg: &str) -> Diag { Diag { level: 2, line: 0, col: 0, msg: msg.to_string(), fix: String::new() } }
    pub fn level_name(&self) -> &'static str { match self.level { 0 => "error", 1 => "warning", _ => "note" } }
    pub fn render(&self, file: &str) -> String {
        let loc = if self.line > 0 { format!("{}:{}:{}: ", file, self.line, self.col.max(1)) } else { String::new() };
        let fix = if self.fix.is_empty() { String::new() } else { format!("; fix: {}", self.fix) };
        format!("{}{}: {}{}", loc, self.level_name(), self.msg, fix)
    }
}

#[derive(Clone)]
pub struct Prop { pub key: String, pub vals: Vec<String>, pub col: usize }

#[derive(Clone)]
pub struct Elem { pub kind: String, pub line: usize, pub col: usize, pub props: Vec<Prop>, pub table: Option<usize> }

impl Elem {
    pub fn prop(&self, k: &str) -> Option<&Prop> { self.props.iter().find(|p| p.key == k) }
    pub fn text(&self, k: &str) -> Option<String> { self.prop(k).map(|p| p.vals.join(",")) }
}

pub struct Table { pub name: String, pub path: Option<String>, pub cols: Vec<String>, pub data: Vec<Vec<String>>, pub line: usize, pub stdin: bool }

impl Table {
    pub fn col(&self, name: &str) -> Option<&Vec<String>> {
        for (i, c) in self.cols.iter().enumerate() { if c == name { return Some(&self.data[i]); } }
        None
    }
}

pub struct Spec {
    pub title: String, pub subtitle: String, pub xlabel: String, pub ylabel: String,
    pub theme: String, pub w: usize, pub h: usize, pub scale: f64,
    pub xlog: bool, pub ylog: bool, pub xlim: Option<(f64, f64)>, pub ylim: Option<(f64, f64)>,
    pub legend: String, pub grid: bool, pub xrot: Option<f64>,
    pub elems: Vec<Elem>, pub tables: Vec<Table>,
    pub lim_line: usize,
}

impl Spec {
    pub fn new() -> Spec {
        Spec { title: String::new(), subtitle: String::new(), xlabel: String::new(), ylabel: String::new(), theme: "light".to_string(),
               w: 800, h: 500, scale: 1.0, xlog: false, ylog: false, xlim: None, ylim: None, legend: "auto".to_string(),
               grid: true, xrot: None, elems: Vec::new(), tables: Vec::new(), lim_line: 0 }
    }
}

pub const KINDS: [&str; 7] = ["line", "bar", "scatter", "hist", "area", "heatmap", "box"];
const COMMANDS: [&str; 17] = ["title", "subtitle", "xlabel", "ylabel", "theme", "size", "xlog", "ylog", "xlim", "ylim", "legend", "grid", "xrot", "scale", "data", "csv", "end"];
pub const THEMES: [&str; 3] = ["light", "dark", "paper"];
const LEGENDS: [&str; 7] = ["auto", "off", "tl", "tr", "bl", "br", "out"];

pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect(); let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let c = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + c);
        }
        prev = cur;
    }
    prev[b.len()]
}

pub fn suggest(word: &str, options: &[&str]) -> Option<String> {
    let mut best: Option<(usize, &str)> = None;
    for o in options {
        let d = edit_distance(&word.to_lowercase(), o);
        if best.map(|b| d < b.0).unwrap_or(true) { best = Some((d, o)); }
    }
    match best { Some((d, o)) if d <= 2 + word.len() / 4 => Some(o.to_string()), _ => None }
}

/// Split a line into (token, column) respecting "double quotes". Returns None for an unterminated quote.
fn tokenize(line: &str) -> Result<Vec<(String, usize)>, usize> {
    let cs: Vec<char> = line.chars().collect();
    let mut out: Vec<(String, usize)> = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i].is_whitespace() { i += 1; continue; }
        let start = i;
        let mut tok = String::new();
        while i < cs.len() && !cs[i].is_whitespace() {
            if cs[i] == '"' {
                let q = i;
                i += 1;
                while i < cs.len() && cs[i] != '"' { tok.push(cs[i]); i += 1; }
                if i >= cs.len() { return Err(q + 1); }
                i += 1;
            } else { tok.push(cs[i]); i += 1; }
        }
        if tok == "#" && !line[..].is_empty() { break; }
        out.push((tok, start + 1));
    }
    Ok(out)
}

/// split a value list on commas, honoring "quotes" (quotes were already removed by tokenize, so split plainly
/// unless the raw token had quotes: we re-split on a private marker)
fn split_list(raw: &str) -> Vec<String> {
    if raw.is_empty() { return vec![]; }
    raw.split(',').map(|s| s.to_string()).collect()
}

fn rest_of(line: &str, toks: &[(String, usize)]) -> String {
    if toks.len() < 2 { return String::new(); }
    let c: Vec<char> = line.chars().collect();
    let from = toks[1].1 - 1;
    let mut s: String = c[from..].iter().collect();
    // strip trailing comment " # ..."
    if let Some(p) = s.find(" # ") { s.truncate(p); }
    let t = s.trim().to_string();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') { t[1..t.len() - 1].to_string() } else { t }
}

pub fn parse_csv(text: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let first = text.lines().next().unwrap_or("");
    let delim = if first.matches('\t').count() > first.matches(',').count() { '\t' } else if first.matches(';').count() > first.matches(',').count() { ';' } else { ',' };
    let mut rows: Vec<Vec<String>> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() { continue; }
        let mut cells: Vec<String> = Vec::new();
        let mut cur = String::new();
        let mut q = false;
        let cs: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < cs.len() {
            let c = cs[i];
            if q {
                if c == '"' { if i + 1 < cs.len() && cs[i + 1] == '"' { cur.push('"'); i += 1; } else { q = false; } } else { cur.push(c); }
            } else if c == '"' { q = true; }
            else if c == delim { cells.push(cur.trim().to_string()); cur = String::new(); }
            else { cur.push(c); }
            i += 1;
        }
        cells.push(cur.trim().to_string());
        rows.push(cells);
    }
    if rows.is_empty() { return (vec![], vec![]); }
    let mut header = rows.remove(0);
    if let Some(f) = header.first_mut() { if f.starts_with('\u{feff}') { *f = f.trim_start_matches('\u{feff}').to_string(); } }
    let mut data: Vec<Vec<String>> = vec![Vec::new(); header.len()];
    for r in rows { for (j, col) in data.iter_mut().enumerate() { col.push(r.get(j).cloned().unwrap_or_default()); } }
    (header, data)
}

pub fn parse_dsl(text: &str) -> (Spec, Vec<Diag>) {
    let mut sp = Spec::new();
    let mut ds: Vec<Diag> = Vec::new();
    let mut cur_table: Option<usize> = None;
    let mut csv_block: Option<(usize, String)> = None;
    let mut explicit_size = false;
    for (idx, line) in text.lines().enumerate() {
        let ln = idx + 1;
        if let Some((start, buf)) = csv_block.as_mut() {
            if line.trim() == "end" {
                let (cols, data) = parse_csv(buf);
                let name = format!("csv@{}", start);
                sp.tables.push(Table { name, path: None, cols, data, line: *start, stdin: false });
                cur_table = Some(sp.tables.len() - 1);
                csv_block = None;
            } else { buf.push_str(line); buf.push('\n'); }
            continue;
        }
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') { continue; }
        let toks = match tokenize(line) { Ok(t) => t, Err(c) => { ds.push(Diag::err(ln, c, "unterminated double quote", "close the quote, or remove it")); continue; } };
        if toks.is_empty() { continue; }
        let cmd = toks[0].0.to_lowercase();
        let ccol = toks[0].1;
        let cmd = match cmd.as_str() { "histogram" => "hist".to_string(), "boxplot" => "box".to_string(), "heat" => "heatmap".to_string(), "scatterplot" => "scatter".to_string(), _ => cmd };
        if KINDS.contains(&cmd.as_str()) {
            let mut props: Vec<Prop> = Vec::new();
            let mut table = cur_table;
            for (tok, col) in toks.iter().skip(1) {
                match tok.find('=') {
                    None => { ds.push(Diag::err(ln, *col, &format!("expected key=value, found `{}`", tok), &format!("write it as key=value, e.g. `x={}`", tok))); }
                    Some(p) => {
                        let key = tok[..p].to_lowercase();
                        let val = &tok[p + 1..];
                        if key == "data" {
                            sp.tables.push(Table { name: val.to_string(), path: Some(val.to_string()), cols: vec![], data: vec![], line: ln, stdin: val == "-" });
                            table = Some(sp.tables.len() - 1);
                            continue;
                        }
                        props.push(Prop { key, vals: split_list(val), col: *col + p + 1 });
                    }
                }
            }
            sp.elems.push(Elem { kind: cmd, line: ln, col: ccol, props, table });
            continue;
        }
        let arg = rest_of(line, &toks);
        let acol = if toks.len() > 1 { toks[1].1 } else { ccol };
        match cmd.as_str() {
            "title" => sp.title = arg,
            "subtitle" => sp.subtitle = arg,
            "xlabel" => sp.xlabel = arg,
            "ylabel" => sp.ylabel = arg,
            "theme" => {
                let a = arg.to_lowercase();
                if THEMES.contains(&a.as_str()) { sp.theme = a; } else {
                    let fix = match suggest(&a, &THEMES) { Some(s) => format!("did you mean `{}`? themes: light, dark, paper", s), None => "use one of: light, dark, paper".to_string() };
                    ds.push(Diag::err(ln, acol, &format!("unknown theme `{}`", arg), &fix));
                }
            }
            "size" => {
                let n: Vec<usize> = toks.iter().skip(1).filter_map(|t| t.0.parse::<usize>().ok()).collect();
                if n.len() == 2 && n[0] >= 120 && n[0] <= 4000 && n[1] >= 120 && n[1] <= 4000 { sp.w = n[0]; sp.h = n[1]; explicit_size = true; }
                else { ds.push(Diag::err(ln, acol, "size needs two integers between 120 and 4000", "e.g. `size 800 500`")); }
            }
            "scale" => match arg.parse::<f64>() { Ok(v) if v >= 0.5 && v <= 4.0 => sp.scale = v, _ => ds.push(Diag::err(ln, acol, "scale must be a number between 0.5 and 4", "e.g. `scale 2` for a 2x PNG")) },
            "xlog" => sp.xlog = arg != "off" && arg != "false",
            "ylog" => sp.ylog = arg != "off" && arg != "false",
            "grid" => sp.grid = !(arg == "off" || arg == "false" || arg == "0"),
            "xrot" => match arg.parse::<f64>() { Ok(v) if v >= -90.0 && v <= 90.0 => sp.xrot = Some(v), _ => ds.push(Diag::err(ln, acol, "xrot must be an angle between -90 and 90", "e.g. `xrot 45`")) },
            "legend" => {
                let a = arg.to_lowercase();
                let a = match a.as_str() { "none" | "false" | "no" => "off".to_string(), "outside" | "top" => "out".to_string(), "best" => "auto".to_string(),
                    "upper left" | "topleft" => "tl".to_string(), "upper right" | "topright" => "tr".to_string(), "lower left" | "bottomleft" => "bl".to_string(), "lower right" | "bottomright" => "br".to_string(), _ => a };
                if LEGENDS.contains(&a.as_str()) { sp.legend = a; } else {
                    ds.push(Diag::err(ln, acol, &format!("unknown legend position `{}`", arg), "use one of: auto, off, tl, tr, bl, br, out"));
                }
            }
            "xlim" | "ylim" => {
                let n: Vec<f64> = toks.iter().skip(1).filter_map(|t| t.0.parse::<f64>().ok().or_else(|| crate::ticks::parse_date(&t.0))).collect();
                if n.len() == 2 && n[0] < n[1] {
                    if cmd == "xlim" { sp.xlim = Some((n[0], n[1])); } else { sp.ylim = Some((n[0], n[1])); }
                    sp.lim_line = ln;
                } else { ds.push(Diag::err(ln, acol, &format!("{} needs two numbers, low then high", cmd), &format!("e.g. `{} 0 100`", cmd))); }
            }
            "data" => {
                if arg.is_empty() { ds.push(Diag::err(ln, ccol, "data needs a file name", "e.g. `data sales.csv` (use `data -` for CSV on stdin)")); }
                else {
                    sp.tables.push(Table { name: arg.clone(), path: Some(arg.clone()), cols: vec![], data: vec![], line: ln, stdin: arg == "-" });
                    cur_table = Some(sp.tables.len() - 1);
                }
            }
            "csv" => { csv_block = Some((ln, String::new())); }
            "end" => ds.push(Diag::err(ln, ccol, "`end` without a matching `csv` block", "remove it, or start the block with a line that says `csv`")),
            _ => {
                let mut all: Vec<&str> = COMMANDS.to_vec();
                all.extend(KINDS.iter());
                let fix = match suggest(&cmd, &all) { Some(s) => format!("did you mean `{}`? run `plot spec` for the language", s), None => "elements are line, bar, scatter, hist, area, heatmap, box; run `plot spec` for the language".to_string() };
                ds.push(Diag::err(ln, ccol, &format!("unknown command `{}`", toks[0].0), &fix));
            }
        }
    }
    if let Some((start, _)) = csv_block { ds.push(Diag::err(start, 1, "`csv` block is never closed", "add a line that says `end` after the last CSV row")); }
    let _ = explicit_size;
    (sp, ds)
}

// ---------- JSON input ----------

fn jscalar(j: &J) -> String {
    match j {
        J::Str(s) => s.clone(),
        J::Num(n) => if n.is_nan() { String::new() } else { format!("{}", n) },
        J::Bool(b) => format!("{}", b),
        _ => String::new(),
    }
}

fn jvals(j: &J) -> Vec<String> {
    match j { J::Arr(a) => a.iter().map(jscalar).collect(), other => vec![jscalar(other)] }
}

fn jtable(j: &J, name: &str, line: usize) -> Option<Table> {
    match j {
        J::Obj(o) => {
            let mut cols = Vec::new(); let mut data = Vec::new();
            for (k, v) in o { cols.push(k.clone()); data.push(jvals(v)); }
            Some(Table { name: name.to_string(), path: None, cols, data, line, stdin: false })
        }
        J::Arr(rows) => {
            let mut cols: Vec<String> = Vec::new();
            for r in rows { if let J::Obj(o) = r { for (k, _) in o { if !cols.contains(k) { cols.push(k.clone()); } } } }
            let mut data: Vec<Vec<String>> = vec![Vec::new(); cols.len()];
            for r in rows { for (i, c) in cols.iter().enumerate() { data[i].push(r.get(c).map(jscalar).unwrap_or_default()); } }
            Some(Table { name: name.to_string(), path: None, cols, data, line, stdin: false })
        }
        J::Str(s) => Some(Table { name: s.clone(), path: Some(s.clone()), cols: vec![], data: vec![], line, stdin: s == "-" }),
        _ => None,
    }
}

pub fn parse_json(text: &str) -> (Spec, Vec<Diag>) {
    let mut sp = Spec::new();
    let mut ds: Vec<Diag> = Vec::new();
    let j = match json::parse(text) {
        Ok(j) => j,
        Err(e) => { ds.push(Diag::err(e.line, e.col, &format!("invalid JSON: {}", e.msg), "fix the JSON syntax (or use the line-per-element DSL: run `plot spec`)")); return (sp, ds); }
    };
    let obj = match &j { J::Obj(o) => o, _ => { ds.push(Diag::err(1, 1, "the JSON spec must be an object", "wrap it: {\"charts\": [...]}")); return (sp, ds); } };
    let mut default_table: Option<usize> = None;
    for (k, v) in obj.iter() {
        match k.as_str() {
            "title" => sp.title = jscalar(v), "subtitle" => sp.subtitle = jscalar(v),
            "xlabel" => sp.xlabel = jscalar(v), "ylabel" => sp.ylabel = jscalar(v),
            "theme" => { let t = jscalar(v); if THEMES.contains(&t.as_str()) { sp.theme = t; } else { ds.push(Diag::err(1, 1, &format!("unknown theme `{}`", t), "use light, dark or paper")); } }
            "size" => if let J::Arr(a) = v { if a.len() == 2 { sp.w = a[0].as_f64().unwrap_or(800.0) as usize; sp.h = a[1].as_f64().unwrap_or(500.0) as usize; } },
            "scale" => sp.scale = v.as_f64().unwrap_or(1.0).max(0.5).min(4.0),
            "xlog" => sp.xlog = matches!(v, J::Bool(true)), "ylog" => sp.ylog = matches!(v, J::Bool(true)),
            "grid" => sp.grid = !matches!(v, J::Bool(false)),
            "xrot" => sp.xrot = v.as_f64(),
            "legend" => { let t = jscalar(v); let t = if matches!(v, J::Bool(false)) { "off".to_string() } else { t }; if LEGENDS.contains(&t.as_str()) { sp.legend = t; } else { ds.push(Diag::err(1, 1, &format!("unknown legend `{}`", t), "use auto, off, tl, tr, bl, br or out")); } }
            "xlim" | "ylim" => if let J::Arr(a) = v { if a.len() == 2 { if let (Some(l), Some(h)) = (a[0].as_f64(), a[1].as_f64()) { if k == "xlim" { sp.xlim = Some((l, h)); } else { sp.ylim = Some((l, h)); } } } },
            "data" => { if let Some(t) = jtable(v, "data", 1) { sp.tables.push(t); default_table = Some(sp.tables.len() - 1); } }
            "charts" | "elements" => {
                if let J::Arr(items) = v {
                    for (i, it) in items.iter().enumerate() {
                        let kind = it.get("type").and_then(|t| t.as_str()).unwrap_or("").to_lowercase();
                        let kind = match kind.as_str() { "histogram" => "hist".to_string(), "boxplot" => "box".to_string(), "heat" => "heatmap".to_string(), _ => kind };
                        if !KINDS.contains(&kind.as_str()) {
                            let fix = match suggest(&kind, &KINDS) { Some(s) => format!("did you mean `{}`? types: line, bar, scatter, hist, area, heatmap, box", s), None => "types: line, bar, scatter, hist, area, heatmap, box".to_string() };
                            ds.push(Diag::err(1, 1, &format!("charts[{}]: unknown or missing \"type\" `{}`", i, kind), &fix));
                            continue;
                        }
                        let mut table = default_table;
                        let mut props: Vec<Prop> = Vec::new();
                        if let J::Obj(o) = it {
                            for (pk, pv) in o {
                                if pk == "type" { continue; }
                                if pk == "data" { if let Some(t) = jtable(pv, "data", 1) { sp.tables.push(t); table = Some(sp.tables.len() - 1); } continue; }
                                props.push(Prop { key: pk.to_lowercase(), vals: jvals(pv), col: 1 });
                            }
                        }
                        sp.elems.push(Elem { kind, line: 1, col: 1, props, table });
                    }
                }
            }
            other => {
                let keys = ["title", "subtitle", "xlabel", "ylabel", "theme", "size", "scale", "xlog", "ylog", "grid", "xrot", "legend", "xlim", "ylim", "data", "charts"];
                let fix = match suggest(other, &keys) { Some(s) => format!("did you mean \"{}\"?", s), None => "valid keys: title, xlabel, ylabel, theme, size, legend, data, charts".to_string() };
                ds.push(Diag::err(1, 1, &format!("unknown key \"{}\"", other), &fix));
            }
        }
    }
    (sp, ds)
}

pub fn parse(text: &str) -> (Spec, Vec<Diag>) {
    if text.trim_start().starts_with('{') { parse_json(text) } else { parse_dsl(text) }
}

/// Load CSV files named by `data` lines. `read` maps a path to its content (None when missing).
pub fn load_tables(sp: &mut Spec, read: &mut dyn FnMut(&str) -> Option<String>, ds: &mut Vec<Diag>) {
    for t in sp.tables.iter_mut() {
        if let Some(p) = t.path.clone() {
            match read(&p) {
                Some(txt) => { let (c, d) = parse_csv(&txt); t.cols = c; t.data = d; }
                None => ds.push(Diag::err(t.line, 1, &format!("cannot read data file `{}`", p),
                    if t.stdin { "pipe CSV on stdin, or name a file: `data sales.csv`" } else { "check the path (relative paths resolve against the spec file's folder, then the current folder)" })),
            }
        }
    }
}
