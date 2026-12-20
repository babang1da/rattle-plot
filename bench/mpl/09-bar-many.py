import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/monthly24.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.bar([r["month"] for r in rows], [float(r["signups"]) for r in rows])
ax.set_title("Signups per month", loc="left", fontweight="bold")
plt.setp(ax.get_xticklabels(), rotation=45, ha="right")
fig.tight_layout()
fig.savefig("out/mpl-09-bar-many.png")
