import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/revenue.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
x = [r["month"] for r in rows]
for c in ("north", "south", "east"):
    ax.plot(x, [float(r[c]) for r in rows], label=c, linewidth=2)
ax.set_title("Monthly revenue", loc="left", fontweight="bold")
ax.set_ylabel("Revenue (k)")
ax.legend()
fig.tight_layout()
fig.savefig("out/mpl-01-line-revenue.png")
