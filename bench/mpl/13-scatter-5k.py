import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/big.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.scatter([float(r["x"]) for r in rows], [float(r["y"]) for r in rows], s=10, alpha=0.4)
ax.set_title("5,000 points", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-13-scatter-5k.png")
