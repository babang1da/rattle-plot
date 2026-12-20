import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/two.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
for c in ("control", "treated"):
    ax.hist([float(r[c]) for r in rows], bins=25, alpha=0.6, label=c)
ax.set_title("Control vs treated", loc="left", fontweight="bold")
ax.legend()
fig.tight_layout()
fig.savefig("out/mpl-17-hist-two.png")
