import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/users.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
x = [float(r["week"]) for r in rows]
y = [float(r["users"]) for r in rows]
ax.fill_between(x, y, alpha=0.3)
ax.plot(x, y)
ax.set_title("Weekly active users", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-19-area-single.png")
