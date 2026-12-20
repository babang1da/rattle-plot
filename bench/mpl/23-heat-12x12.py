import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/grid12.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
cols = [c for c in rows[0] if c != "r"]
m = [[float(r[c]) for c in cols] for r in rows]
im = ax.imshow(m, cmap="RdBu_r")
ax.set_xticks(range(len(cols)), cols)
ax.set_yticks(range(len(rows)), [r["r"] for r in rows])
fig.colorbar(im)
ax.set_title("Signal grid", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-23-heat-12x12.png")
