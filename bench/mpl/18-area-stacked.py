import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/traffic.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
x = [float(r["day"]) for r in rows]
ax.stackplot(x, *[[float(r[c]) for r in rows] for c in ("web", "mobile", "api")], labels=["web", "mobile", "api"])
ax.set_title("Daily traffic by channel", loc="left", fontweight="bold")
ax.legend(loc="upper left")
fig.tight_layout()
fig.savefig("out/mpl-18-area-stacked.png")
