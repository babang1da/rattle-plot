import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/clusters.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.scatter([float(r["x"]) for r in rows], [float(r["y"]) for r in rows], alpha=0.6)
ax.set_title("Three clusters", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-11-scatter-clusters.png")
