import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/compare.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
x = [float(r["x"]) for r in rows]
for c in ("before", "after"):
    y = [float(r[c]) for r in rows]
    ax.fill_between(x, y, alpha=0.3)
    ax.plot(x, y, label=c)
ax.set_title("Before and after", loc="left", fontweight="bold")
ax.legend()
fig.tight_layout()
fig.savefig("out/mpl-20-area-overlay.png")
