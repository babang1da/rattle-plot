# plot

**Charts for AI agents. One 1 MB file, no Python.** Your agent writes 5 lines, gets a PNG and a list of what is wrong with it.

Written in [Rattle](https://github.com/anthropics/rattle) (Rust dialect). Static x86-64 Linux binary of 1.0 MB. MIT.

![six chart types](docs/gallery/grid.png)

```text
title Revenue by quarter
data sales.csv
line x=quarter y=north,south
ylabel USD k
```
```console
$ plot chart.plot -o chart.png
wrote chart.png (800x500, 30.5 KB, 8 ms)
chart.plot:3:1: warning: series `south`: 1 of 4 values are empty or NaN (row 3); fix: they are skipped and lines break at the gaps; fill or drop those rows if that is wrong
```

## Install (for an agent)

Tell your agent (Claude Code, Codex, Cursor, ...):

> Install plot with `curl -fsSL https://raw.githubusercontent.com/OWNER/plot/main/install.sh | PLOT_REPO=OWNER/plot sh`, run `plot spec`, and use plot for every chart I ask for.

`install.sh` downloads one checksummed binary to `~/.local/bin`, and the skill to `~/.claude/skills/plot` (`PLOT_MCP=1` also runs
`claude mcp add plot -- plot mcp`). Linux x86-64 only; macOS and Windows: Docker or WSL. Build from source: [docs/TOOLCHAIN.md](docs/TOOLCHAIN.md).
*(Replace `OWNER` once the repository is published.)*

## What the agent gets

- **`plot spec`** prints the whole language in about 800 tokens. One line per element: `line bar scatter hist area heatmap`.
- **Checks, Bob-style:** `warning: ...; fix: ...` for overlapping labels, legend covering data, clipped labels, more series than
  palette colors, colors that look alike with color-vision deficiency (protan/deutan/tritan), empty/NaN series, non-numeric cells,
  `log` of values <= 0, and data that falls outside `xlim/ylim`. Spec errors say line, column and fix:
  `t.plot:2:10: error: unknown key yy for line; fix: did you mean y?`
- **`--json`** summarizes the chart so the agent can check it without seeing it: axis ranges and ticks, per-series point counts,
  min/max/mean, where the max is, outliers (Tukey fences), missing values, legend position.
- **PNG and SVG** (SVG text is outlines, so it renders the same everywhere). Themes: `light`, `dark`, `paper`. `scale 2` for sharper PNGs.
- **MCP server** (`plot mcp`, tools `plot_render` and `plot_spec`), a `SKILL.md`, JSON specs, CSV from files, stdin or inline.

![themes](docs/gallery/themes.png)

## Benchmark

Same 24 charts, same data, plot vs matplotlib 3.11.2 (Python 3.13, `figsize=(8,5), dpi=100, tight_layout`, stdlib `csv`, no pandas).
Whole run = process start + read CSV + draw + save PNG, cold start each time, 15 runs (plot) / 7 runs (matplotlib), median per chart.

| | plot | matplotlib | ratio |
|---|---|---|---|
| **Whole run, geometric mean over 24 charts** | 14 ms | 1,158 ms | **80x** (range 46x to 131x) |
| Peak memory (median) | 4.2 MB | 70.6 MB | 17x |
| Script size, tokens (median, cl100k proxy) | 22 | 127 | 5.9x |
| *Draw only* (plot in-process vs warm matplotlib process) | 8.4 ms | 178 ms | 20x |

![bench](bench/summary.png)

**Honest caveats.** Most of the 80x is Python start-up: `import matplotlib.pyplot` alone takes 911 ms here (bare `python3` 22 ms). In a long-lived
process, matplotlib draws a chart in about 180 ms (the "draw only" row), so a notebook user sees 20x, not 80x, and has far more chart types.
The first matplotlib run with an empty font cache took 1.4 s. Absolute numbers depend on the machine (8 cores, AVX2, matplotlib installed with
`pip --target`); the ratios held across two runs (77x and 80x). Tokens are `tiktoken` cl100k counts, a proxy for Claude's tokenizer.
The binary is built with the O3 backend; no benchmark uses another build. Reproduce everything: `bench/gen.py` then `bench/run.py`
(see the docstring), results in `bench/results.{csv,json}`.

## Quality

Charts are meant to look at least as good as matplotlib defaults: Inter (subset, OFL) text, antialiased everything, nice ticks, recessive
grid, a colour-blind-aware palette. Side-by-side with matplotlib: `bench/side_by_side.py`. Typography is the weak
spot: glyphs are unhinted and not kerned, so tiny text (< 11 px) is softer than FreeType's. Use `scale 2` for slides.

## Proofs

`scripts/build.sh` builds with `--proved --release`: the compiler checked the whole program (parser, rasterizer, deflate, MCP, ...) and
gave it a verdict, a machine-checked memory-safety result relative to Rattle's x86-64 Linux model, in the Rust dialect, with no
handwritten contracts. That does **not** mean the charts are correct, that it cannot panic (a bad index aborts the process), or that it is
safe on hostile input: Rattle is a research preview, "not security audited". The compiler is an unofficial prebuilt binary, verified against
a second independent build ([docs/TOOLCHAIN.md](docs/TOOLCHAIN.md)). Correctness is covered by `tests/run.sh` (23 cases) and the bench outputs.

## Limits

- Six chart types. No box/violin/pie/dual axes (dual axes are deliberately missing), no annotations, no dates (dates are categories), no interactivity.
- Linux x86-64 binary (Rattle limit). No network: data comes from files, stdin or inline.
- Legend placement and overlap checks are heuristics on bounding boxes; they can miss and can over-warn.
- Color-vision checks use the Machado 2009 model; they flag pairs under a threshold, they are not a medical claim.
- Stacked area/bar need the same x in every series. Histogram bins are 1-2-5 aligned.
- Unofficial compiler, research-preview language; see Proofs.

## Layout

`src/` (Rust dialect): `font.rs` TTF parser, `raster.rs` AA rasterizer, `png.rs` deflate+PNG, `spec.rs` DSL/JSON/CSV, `model.rs` data and checks,
`render.rs` layout, `scene.rs` PNG/SVG backends, `summary.rs` JSON, `mcp.rs`. `bench/`, `tests/`, `docs/`, `examples/`.
MIT; third-party notices in [NOTICE.md](NOTICE.md).
