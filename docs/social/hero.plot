theme dark
size 700 640
title 80x faster than matplotlib
subtitle Whole run in ms, cold start, log scale. 24-chart geomean.
data bench.csv
bar x=chart y=matplotlib color=#8a8f98
bar x=chart y=plot color=#338ced
ylog
legend tr
