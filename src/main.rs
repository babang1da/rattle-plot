// plot: charts for AI agents. One small binary, no Python.
mod color; mod engine; mod font; mod fontdata; mod json; mod langspec; mod mcp; mod model; mod png; mod raster; mod render; mod scene; mod spec; mod summary; mod ticks;

use std::io::{Read, Write};
use scene::Fonts;
use spec::Diag;

pub const VERSION: &str = "0.1.0";

const HELP: &str = "plot 0.1.0: charts for AI agents
usage:
  plot spec                         print the chart language (about 800 tokens)
  plot SPEC [-o OUT.png|OUT.svg]    render a spec file (DSL or JSON); `-` reads the spec from stdin
        [--json] [--scale N] [--theme light|dark|paper] [--quiet]
  plot check SPEC                   run the checks only, write nothing
  plot mcp                          MCP server on stdio (tool: plot_render)
  plot version
exit code: 0 ok (warnings allowed), 1 spec error, 2 usage error
";

fn read_stdin() -> String { let mut s = String::new(); let _ = std::io::stdin().read_to_string(&mut s); s }

fn print_diags(ds: &[Diag], file: &str, quiet: bool) {
    for d in ds { if quiet && d.level == 2 { continue; } println!("{}", d.render(file)); }
}

pub fn make_reader<'a>(base: String, stdin_data: &'a mut Option<String>) -> impl FnMut(&str) -> Option<String> + 'a {
    move |p: &str| -> Option<String> {
        if p == "-" {
            if stdin_data.is_none() { *stdin_data = Some(read_stdin()); }
            return stdin_data.clone();
        }
        if !base.is_empty() { if let Ok(s) = std::fs::read_to_string(format!("{}/{}", base, p)) { return Some(s); } }
        std::fs::read_to_string(p).ok()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(run(args));
}

fn run(args: Vec<String>) -> i32 {
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" || args[0] == "help" { print!("{}", HELP); return if args.is_empty() { 2 } else { 0 }; }
    match args[0].as_str() {
        "spec" => { print!("{}", langspec::SPEC); return 0; }
        "version" | "--version" | "-V" => { println!("plot {}", VERSION); return 0; }
        "mcp" => { return mcp::serve(); }
        _ => {}
    }
    let mut input: Option<String> = None; let mut out: Option<String> = None;
    let mut json = false; let mut quiet = false; let mut check_only = false;
    let mut scale: Option<f64> = None; let mut theme: Option<String> = None; let mut bench: usize = 0; let mut stats = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "check" if i == 0 => check_only = true,
            "render" if i == 0 => {}
            "-o" | "--out" => { i += 1; out = args.get(i).cloned(); if out.is_none() { eprintln!("error: -o needs a file name; fix: -o chart.png"); return 2; } }
            "--json" => json = true,
            "--quiet" | "-q" => quiet = true,
            "--stats" => stats = true,
            "--bench" => { i += 1; bench = args.get(i).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0); }
            "--scale" => { i += 1; scale = args.get(i).and_then(|v| v.parse::<f64>().ok()); if scale.is_none() { eprintln!("error: --scale needs a number; fix: --scale 2"); return 2; } }
            "--theme" => { i += 1; theme = args.get(i).cloned(); if theme.is_none() { eprintln!("error: --theme needs a name; fix: --theme dark"); return 2; } }
            _ if a.starts_with("--") => { eprintln!("error: unknown option {}; fix: run `plot help`", a); return 2; }
            _ => { if input.is_none() { input = Some(a.to_string()); } else { eprintln!("error: unexpected argument {}; fix: run `plot help`", a); return 2; } }
        }
        i += 1;
    }
    let input = match input { Some(p) => p, None => { eprintln!("error: no spec file given; fix: plot chart.plot -o chart.png"); return 2; } };
    let from_stdin = input == "-";
    let (text, base, label) = if from_stdin { (read_stdin(), String::new(), "stdin".to_string()) } else {
        match std::fs::read_to_string(&input) {
            Ok(t) => { let b = match input.rfind('/') { Some(p) => input[..p].to_string(), None => String::new() }; (t, b, input.clone()) }
            Err(_) => { eprintln!("error: cannot read {}; fix: check the path (run `plot spec` for the language)", input); return 2; }
        }
    };
    let out_path = match &out {
        Some(o) => o.clone(),
        None => {
            if from_stdin || check_only { String::new() } else {
                let stem = match input.rfind('.') { Some(p) if p > 0 => &input[..p], _ => &input[..] };
                format!("{}.png", stem)
            }
        }
    };
    if !check_only && out_path.is_empty() { eprintln!("error: reading the spec from stdin needs -o; fix: plot - -o chart.png"); return 2; }
    if bench > 0 {
        // in-process timing: parse + read CSV + draw + encode PNG, repeated (no file write); for bench/ only
        let fonts = Fonts::load();
        let mut total = 0.0;
        let mut bytes = 0;
        let mut ph = [0.0f64; 3];
        for _ in 0..bench {
            let t = std::time::Instant::now();
            let mut sd: Option<String> = None;
            let mut rd = make_reader(match input.rfind('/') { Some(p) => input[..p].to_string(), None => String::new() }, &mut sd);
            if let Ok(c) = engine::compile(&text, theme.as_deref(), scale, &mut rd, &fonts) {
                let t1 = t.elapsed().as_secs_f64() * 1000.0;
                let (w, h, rgb) = scene::render_png(&c.out.scene, &fonts, c.spec.scale);
                let t2 = t.elapsed().as_secs_f64() * 1000.0;
                bytes = png::encode_rgb(w, h, &rgb).len();
                let t3 = t.elapsed().as_secs_f64() * 1000.0;
                ph[0] += t1; ph[1] += t2 - t1; ph[2] += t3 - t2;
            }
            total += t.elapsed().as_secs_f64() * 1000.0;
        }
        let nb = bench as f64;
        println!("bench: {:.3} ms per chart over {} runs ({} bytes) [parse+layout {:.2}, raster {:.2}, png {:.2}]", total / nb, bench, bytes, ph[0] / nb, ph[1] / nb, ph[2] / nb);
        return 0;
    }
    let t0 = std::time::Instant::now();
    let fonts = Fonts::load();
    let mut stdin_data: Option<String> = None;
    let mut reader = make_reader(base, &mut stdin_data);
    // a spec can only read stdin as data when the spec itself came from a file
    let compiled = engine::compile(&text, theme.as_deref(), scale, &mut reader, &fonts);
    let c = match compiled {
        Ok(c) => c,
        Err(ds) => {
            if json { println!("{}", summary::errors_json(&ds)); } else { print_diags(&ds, &label, false); }
            return 1;
        }
    };
    let svg = out_path.ends_with(".svg");
    let (bytes, px): (Vec<u8>, (usize, usize)) = if svg {
        (scene::render_svg(&c.out.scene, &fonts).into_bytes(), (c.spec.w, c.spec.h))
    } else {
        let (w, h, rgb) = scene::render_png(&c.out.scene, &fonts, c.spec.scale);
        (png::encode_rgb(w, h, &rgb), (w, h))
    };
    if !check_only {
        if out_path == "-" { let _ = std::io::stdout().write_all(&bytes); return 0; }
        if std::fs::write(&out_path, &bytes).is_err() { eprintln!("error: cannot write {}; fix: check the folder exists and is writable", out_path); return 1; }
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    if json {
        println!("{}", summary::summary_json(if check_only { "" } else { &out_path }, bytes.len(), px, &c.spec, &c.model, &c.out, &c.diags));
    } else {
        if !check_only { println!("wrote {} ({}x{}, {:.1} KB, {:.0} ms)", out_path, px.0, px.1, bytes.len() as f64 / 1024.0, ms); }
        else { println!("ok ({} warnings)", c.diags.iter().filter(|d| d.level == 1).count()); }
        print_diags(&c.diags, &label, quiet);
    }
    if stats {
        let st = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        for l in st.lines() { if l.starts_with("VmHWM:") { println!("peak_rss: {}", l[6..].trim()); } }
    }
    0
}
