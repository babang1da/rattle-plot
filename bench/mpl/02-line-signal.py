import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/signal.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
x = [float(r["t"]) for r in rows]
for c in ("temp", "humidity"):
    ax.plot(x, [float(r[c]) for r in rows], label=c, linewidth=2)
ax.set_title("Sensor readings", loc="left", fontweight="bold")
ax.set_xlabel("Time (s)")
ax.legend()
fig.tight_layout()
fig.savefig("out/mpl-02-line-signal.png")
