import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/langs.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
x = [r["language"] for r in rows]
n = len(x)
for k, c in enumerate(("stars", "forks")):
    ax.bar([i + (k - 0.5) * 0.4 for i in range(n)], [float(r[c]) for r in rows], width=0.4, label=c)
ax.set_xticks(range(n), x)
ax.set_title("Stars and forks", loc="left", fontweight="bold")
ax.legend()
fig.tight_layout()
fig.savefig("out/mpl-06-bar-grouped.png")
