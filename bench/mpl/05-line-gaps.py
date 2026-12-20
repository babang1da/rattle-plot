import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/sensor.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
def f(v):
    return float(v) if v else float("nan")
x = [float(r["t"]) for r in rows]
for c in ("a", "b"):
    ax.plot(x, [f(r[c]) for r in rows], label=c, linewidth=2)
ax.set_title("Sensors with a dropout", loc="left", fontweight="bold")
ax.legend()
fig.tight_layout()
fig.savefig("out/mpl-05-line-gaps.png")
