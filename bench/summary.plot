title Whole run per chart: plot vs matplotlib 3.11
subtitle 24 charts, start + read CSV + draw + save PNG, median of 15 / 7 cold runs (log scale)
data results.csv
bar x=chart y=mpl_ms label=matplotlib
bar x=chart y=plot_ms label=plot
ylog
ylabel milliseconds
size 1100 520
legend out
xrot 60
