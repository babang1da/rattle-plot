import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open("data/latency.csv")))
fig, ax = plt.subplots(figsize=(8, 5), dpi=100)
ax.hist([float(r["ms"]) for r in rows], bins=30)
ax.set_title("Request latency", loc="left", fontweight="bold")
ax.set_xlabel("Latency (ms)")
ax.set_ylabel("Requests")
fig.tight_layout()
fig.savefig("out/mpl-14-hist-latency.png")
