import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/growth.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.plot([float(r["x"]) for r in rows], [float(r["y"]) for r in rows], linewidth=2)
ax.set_yscale("log")
ax.set_title("Exponential growth", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-04-line-log.png")
