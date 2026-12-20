import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/quarters.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
x = [r["quarter"] for r in rows]
bottom = [0.0] * len(x)
for c in ("hardware", "software", "services"):
    v = [float(r[c]) for r in rows]
    ax.bar(x, v, bottom=bottom, label=c)
    bottom = [b + a for b, a in zip(bottom, v)]
ax.set_title("Revenue by segment", loc="left", fontweight="bold")
ax.legend()
fig.tight_layout()
fig.savefig("out/mpl-08-bar-stacked.png")
