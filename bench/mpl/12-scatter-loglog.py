import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/power.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.scatter([float(r["x"]) for r in rows], [float(r["y"]) for r in rows])
ax.set_xscale("log")
ax.set_yscale("log")
ax.set_title("Power law", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-12-scatter-loglog.png")
