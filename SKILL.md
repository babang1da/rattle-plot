---
name: plot
description: Draw charts (line, bar, scatter, histogram, area, heatmap, box plot, time series) as PNG or SVG with the `plot` binary, and get warnings about what is wrong with them. Use whenever the user wants a chart, graph or plot from CSV or inline numbers, instead of writing matplotlib.
---

# plot: charts in 5 lines

`plot` is one small static binary. No Python, no install of libraries. It reads a short spec (and CSV), writes a PNG or SVG,
and prints `warning: ...; fix: ...` lines for everything that is wrong with the chart.

1. If you have not seen the language yet, run `plot spec` (about 800 tokens). Do not guess keys.
2. Write the spec to a file, for example `chart.plot`:

   ```
   title Revenue by quarter
   data sales.csv
   line x=quarter y=north,south
   ylabel USD k
   ```
3. Run `plot chart.plot -o chart.png --json`.
4. Read the output. Every `warning:` has a `fix:`. Apply the fix and run again until there is none, or you can say why
   a warning does not matter. `error:` means nothing was drawn: it gives the line, the column and the fix.
5. You can verify the chart without looking at it: `--json` returns axis ranges, tick labels, point counts per series,
   min/max/mean and outliers. Check them against what the user asked for (right columns? right units? gaps?).
6. Show the image to the user, or reference the file.

## Rules of thumb

- One element per line: `line`, `bar`, `scatter`, `hist`, `area`, `heatmap`, `box`. ISO dates in `x` make a time axis. Several `y` columns make several series.
- Non-numeric `x` makes a category axis (bars always do). Empty or `NaN` cells break lines and are reported.
- At most 8 series (the palette has 8 colors). More: group the rest into `other` or make several charts.
- `theme dark` or `theme paper`; `scale 2` for a sharper PNG; `size 1000 600` for a bigger one.
- `.svg` output is self-contained (text is drawn as outlines), good for documents.
- Charts that compare 2 measures with different units: make two charts, do not use two y axes.
- MCP: if the `plot_render` tool is available, call it with `spec` (and `csv` for inline data) instead of the CLI.
