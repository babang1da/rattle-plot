import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/corr.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
cols = [c for c in rows[0] if c != "feature"]
m = [[float(r[c]) for c in cols] for r in rows]
im = ax.imshow(m, cmap="RdBu_r")
ax.set_xticks(range(len(cols)), cols)
ax.set_yticks(range(len(rows)), [r["feature"] for r in rows])
fig.colorbar(im)
ax.set_title("Feature correlation", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-22-heat-corr.png")
