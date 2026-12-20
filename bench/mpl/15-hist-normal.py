import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/normal.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.hist([float(r["v"]) for r in rows], bins=40)
ax.set_title("Score distribution", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-15-hist-normal.png")
