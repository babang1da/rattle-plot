import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/activity.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
dd = list(dict.fromkeys(r["day"] for r in rows))
hh = list(dict.fromkeys(r["hour"] for r in rows))
m = [[0.0] * len(hh) for _ in dd]
for r in rows:
    m[dd.index(r["day"])][hh.index(r["hour"])] = float(r["events"])
im = ax.imshow(m, cmap="viridis")
ax.set_xticks(range(len(hh)), hh)
ax.set_yticks(range(len(dd)), dd)
fig.colorbar(im)
ax.set_title("Events by weekday and hour", loc="left", fontweight="bold")
fig.tight_layout()
fig.savefig("out/mpl-21-heat-activity.png")
