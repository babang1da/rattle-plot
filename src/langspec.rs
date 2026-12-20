pub const SPEC: &str = "plot spec: one line per element. `#` starts a comment line.
GLOBAL (all optional)
  title TEXT | subtitle TEXT | xlabel TEXT | ylabel TEXT
  theme light|dark|paper      size W H (default 800 500)      scale 2 (PNG pixel ratio)
  xlog | ylog                 xlim LO HI | ylim LO HI
  legend auto|off|tl|tr|bl|br|out      grid on|off      xrot DEG
  data FILE.csv               default table for the elements below (`data -` reads stdin)
  csv ... end                 inline CSV (header row first) between `csv` and `end` lines
ELEMENTS  KIND key=value ...   (values: a CSV column, or inline numbers/words: x=1,2,3)
  line     x=COL y=COL[,COL2..]   one series per y column     width=2 dash=1 marker=1
  bar      x=COL y=COL[,COL2..]   grouped bars (stack=1 stacks)
  scatter  x=COL y=COL            size=8 alpha=0.8
  hist     x=COL                  bins=N density=1
  area     x=COL y=COL[,..]       stack=1
  heatmap  x=COL y=COL z=COL      or matrix: y=ROWNAME z=COLa,COLb,COLc   cmap=div labels=1
  box      y=COL[,COL2..]         one box per column; or x=GROUP y=COL: one box per group. Whiskers 1.5 IQR, dots = outliers
  every element: label=TEXT color=#rrggbb|1..8 alpha=0..1 data=OTHER.csv
  x is optional (1,2,3...). Non-numeric x makes a category axis.
  x cells like 2026-12-20 or 2026-12-20T14:30 make a time axis (calendar ticks; xlim takes dates too). Missing/NaN cells break lines.
EXAMPLE
  title Revenue by quarter
  data sales.csv
  line x=quarter y=north,south
  ylabel USD k
RUN
  plot chart.plot -o chart.png     writes PNG (or .svg); prints `warning: ...; fix: ...` lines
  plot chart.plot --json           adds ranges, point counts, outliers so you can check without looking
  JSON specs work too: {\"title\":..,\"data\":\"f.csv\",\"charts\":[{\"type\":\"line\",\"x\":\"a\",\"y\":[\"b\"]}]}
  Fix every warning, then run again. Exit code 1 = error, spec not drawn.
";
