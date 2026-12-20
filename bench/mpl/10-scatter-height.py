import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/heights.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.scatter([float(r["height"]) for r in rows], [float(r["weight"]) for r in rows], alpha=0.8)
ax.set_title("Height vs weight", loc="left", fontweight="bold")
ax.set_xlabel("Height (cm)")
ax.set_ylabel("Weight (kg)")
fig.tight_layout()
fig.savefig("out/mpl-10-scatter-height.png")
