import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/products.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.bar([r["product"] for r in rows], [float(r["units"]) for r in rows])
ax.set_title("Units sold by product", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-07-bar-single.png")
