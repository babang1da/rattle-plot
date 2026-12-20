import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/price.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.plot([float(r["day"]) for r in rows], [float(r["close"]) for r in rows], linewidth=2)
ax.set_title("Closing price", loc="left", fontweight="bold")
ax.set_ylabel("USD")
fig.tight_layout()
fig.savefig("out/mpl-03-line-price.png")
