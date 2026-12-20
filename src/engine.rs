// Parse -> build -> render, shared by the CLI and the MCP server.
use crate::color;
use crate::model::{self, Model};
use crate::render::{self, Output};
use crate::scene::Fonts;
use crate::spec::{self, Diag, Spec};

pub struct Compiled { pub spec: Spec, pub model: Model, pub out: Output, pub diags: Vec<Diag> }

pub fn compile(text: &str, theme: Option<&str>, scale: Option<f64>, read: &mut dyn FnMut(&str) -> Option<String>, fonts: &Fonts) -> Result<Compiled, Vec<Diag>> {
    let (mut sp, mut ds) = spec::parse(text);
    if let Some(t) = theme { if spec::THEMES.contains(&t) { sp.theme = t.to_string(); } else { ds.push(Diag::err(0, 0, &format!("unknown theme `{}`", t), "use light, dark or paper")); } }
    if let Some(s) = scale { sp.scale = s; }
    spec::load_tables(&mut sp, read, &mut ds);
    if ds.iter().any(|d| d.level == 0) { return Err(ds); }
    let th = match color::theme(&sp.theme) { Some(t) => t, None => return Err(vec![Diag::err(0, 0, "unknown theme", "use light, dark or paper")]) };
    let (m, bd) = model::build(&sp, &th);
    ds.extend(bd);
    if ds.iter().any(|d| d.level == 0) { return Err(ds); }
    let out = render::render(&m, &sp, &th, fonts);
    // order: notes last
    let mut all = ds;
    for d in out.diags.iter() { all.push(Diag { level: d.level, line: d.line, col: d.col, msg: d.msg.clone(), fix: d.fix.clone() }); }
    all.sort_by_key(|d| d.level);
    Ok(Compiled { spec: sp, model: m, out, diags: all })
}
