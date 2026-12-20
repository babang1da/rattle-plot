#!/usr/bin/env python3
"""Generate bench data, the plot specs and the equivalent matplotlib scripts (24 charts).
Run: python3 -I bench/gen.py   (stdlib only; deterministic)"""
import math, os, random
here = os.path.dirname(os.path.abspath(__file__))
D = os.path.join(here, "data"); S = os.path.join(here, "plot"); M = os.path.join(here, "mpl")
for d in (D, S, M): os.makedirs(d, exist_ok=True)
random.seed(2026)

def w(name, header, rows):
    with open(os.path.join(D, name), "w") as f:
        f.write(",".join(header) + "\n")
        for r in rows: f.write(",".join("" if v is None else (("%.4g" % v) if isinstance(v, float) else str(v)) for v in r) + "\n")

months = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"]
a, b, c = 100.0, 80.0, 60.0; rows = []
for m in months:
    a *= 1 + random.uniform(-.02, .09); b *= 1 + random.uniform(-.04, .08); c *= 1 + random.uniform(-.03, .10); rows.append([m, round(a,1), round(b,1), round(c,1)])
w("revenue.csv", ["month","north","south","east"], rows)
w("signal.csv", ["t","temp","humidity"], [[i*0.5, round(18+4*math.sin(i*.5/6)+random.gauss(0,.4),2), round(55+10*math.cos(i*.5/9)+random.gauss(0,1),2)] for i in range(120)])
p = 100.0; rows = []
for i in range(250): p *= 1 + random.gauss(0.0004, 0.012); rows.append([i+1, round(p,2)])
w("price.csv", ["day","close"], rows)
w("growth.csv", ["x","y"], [[i, round(3*math.exp(0.35*i)*random.uniform(.9,1.1),3)] for i in range(1, 25)])
w("sensor.csv", ["t","a","b"], [[i, None if 20 <= i < 24 else round(10+3*math.sin(i/5)+random.gauss(0,.3),2), round(12+2*math.cos(i/7)+random.gauss(0,.3),2)] for i in range(60)])
w("langs.csv", ["language","stars","forks"], [["Rust",98,31],["Go",87,24],["Python",120,44],["TypeScript",76,19],["Zig",34,6],["Rattle",9,2]])
w("products.csv", ["product","units"], [[n, random.randint(40, 400)] for n in ["Alpha","Bravo","Charlie","Delta","Echo","Foxtrot","Golf","Hotel"]])
w("quarters.csv", ["quarter","hardware","software","services"], [["Q%d"%i, random.randint(20,60), random.randint(30,90), random.randint(10,40)] for i in range(1,5)])
w("monthly24.csv", ["month","signups"], [["%s %02d" % (m, y), random.randint(80, 300)] for y in (24, 25) for m in months])
w("heights.csv", ["height","weight"], [[round(h,1), round(0.9*h-90+random.gauss(0,6),1)] for h in (random.gauss(170, 9) for _ in range(160))])
rows = []
for cx, cy in ((2,3),(6,7),(8,2)):
    for _ in range(200): rows.append([round(random.gauss(cx,.9),3), round(random.gauss(cy,.9),3)])
random.shuffle(rows); w("clusters.csv", ["x","y"], rows)
w("power.csv", ["x","y"], [[round(x,3), round(2*x**1.6*random.uniform(.7,1.4),3)] for x in (10**random.uniform(0,3) for _ in range(200))])
w("big.csv", ["x","y"], [[round(random.gauss(0,1),3), round(random.gauss(0,1)*0.6+0.0,3)] for _ in range(5000)])
w("latency.csv", ["ms"], [[round(random.lognormvariate(3.4,.45),2)] for _ in range(1500)])
w("normal.csv", ["v"], [[round(random.gauss(50,12),2)] for _ in range(5000)])
w("bimodal.csv", ["v"], [[round(random.gauss(30,6) if random.random()<.55 else random.gauss(70,9),2)] for _ in range(2000)])
w("two.csv", ["control","treated"], [[round(random.gauss(100,15),2), round(random.gauss(112,15),2)] for _ in range(800)])
w("traffic.csv", ["day","web","mobile","api"], [[i+1, 400+i*6+random.randint(-30,30), 300+i*9+random.randint(-30,30), 120+i*2+random.randint(-10,10)] for i in range(30)])
w("users.csv", ["week","users"], [[i+1, int(1000*math.log(i+2)*random.uniform(.95,1.05))] for i in range(52)])
w("compare.csv", ["x","before","after"], [[i, round(50+10*math.sin(i/4)+random.gauss(0,2),2), round(60+12*math.sin(i/4)+random.gauss(0,2),2)] for i in range(40)])
days = ["Mon","Tue","Wed","Thu","Fri","Sat","Sun"]; rows = []
for d in days:
    for h in range(0, 24, 3):
        base = 40 if d not in ("Sat","Sun") else 15
        rows.append([d, "%02d:00" % h, int(max(0, base*math.exp(-((h-14)/5)**2)+random.randint(0,8)))])
w("activity.csv", ["day","hour","events"], rows)
feats = ["f%d" % i for i in range(1, 9)]
rows = []
for i in range(8): rows.append([feats[i]] + [round(1.0 if i == j else math.cos((i-j)*0.7)*random.uniform(.5,1)*math.exp(-abs(i-j)/6), 2) for j in range(8)])
w("corr.csv", ["feature"] + feats, rows)
w("grid12.csv", ["r"] + ["c%d" % j for j in range(12)], [["r%d" % i] + [round(math.sin(i/2.0)*math.cos(j/2.0)*100+random.gauss(0,5),1) for j in range(12)] for i in range(12)])
w("small.csv", ["team","wins","losses","draws"], [["A",12,3,2],["B",9,6,4],["C",7,8,5],["D",3,12,1]])

# (name, kind, csv, spec-lines, mpl-body)
CH = []
def add(name, plot, mpl): CH.append((name, plot, mpl))

add("01-line-revenue", "title Monthly revenue\ndata data/revenue.csv\nline x=month y=north,south,east\nylabel Revenue (k)\n",
 'x = [r["month"] for r in rows]\nfor c in ("north", "south", "east"):\n    ax.plot(x, [float(r[c]) for r in rows], label=c, linewidth=2)\nax.set_title("Monthly revenue", loc="left", fontweight="bold")\nax.set_ylabel("Revenue (k)")\nax.legend()')
add("02-line-signal", "title Sensor readings\ndata data/signal.csv\nline x=t y=temp,humidity\nxlabel Time (s)\n",
 'x = [float(r["t"]) for r in rows]\nfor c in ("temp", "humidity"):\n    ax.plot(x, [float(r[c]) for r in rows], label=c, linewidth=2)\nax.set_title("Sensor readings", loc="left", fontweight="bold")\nax.set_xlabel("Time (s)")\nax.legend()')
add("03-line-price", "title Closing price\ndata data/price.csv\nline x=day y=close\nylabel USD\n",
 'ax.plot([float(r["day"]) for r in rows], [float(r["close"]) for r in rows], linewidth=2)\nax.set_title("Closing price", loc="left", fontweight="bold")\nax.set_ylabel("USD")')
add("04-line-log", "title Exponential growth\ndata data/growth.csv\nline x=x y=y\nylog\n",
 'ax.plot([float(r["x"]) for r in rows], [float(r["y"]) for r in rows], linewidth=2)\nax.set_yscale("log")\nax.set_title("Exponential growth", loc="left", fontweight="bold")')
add("05-line-gaps", "title Sensors with a dropout\ndata data/sensor.csv\nline x=t y=a,b\n",
 'def f(v):\n    return float(v) if v else float("nan")\nx = [float(r["t"]) for r in rows]\nfor c in ("a", "b"):\n    ax.plot(x, [f(r[c]) for r in rows], label=c, linewidth=2)\nax.set_title("Sensors with a dropout", loc="left", fontweight="bold")\nax.legend()')
add("06-bar-grouped", "title Stars and forks\ndata data/langs.csv\nbar x=language y=stars,forks\n",
 'x = [r["language"] for r in rows]\nn = len(x)\nfor k, c in enumerate(("stars", "forks")):\n    ax.bar([i + (k - 0.5) * 0.4 for i in range(n)], [float(r[c]) for r in rows], width=0.4, label=c)\nax.set_xticks(range(n), x)\nax.set_title("Stars and forks", loc="left", fontweight="bold")\nax.legend()')
add("07-bar-single", "title Units sold by product\ndata data/products.csv\nbar x=product y=units\n",
 'ax.bar([r["product"] for r in rows], [float(r["units"]) for r in rows])\nax.set_title("Units sold by product", loc="left", fontweight="bold")')
add("08-bar-stacked", "title Revenue by segment\ndata data/quarters.csv\nbar x=quarter y=hardware,software,services stack=1\n",
 'x = [r["quarter"] for r in rows]\nbottom = [0.0] * len(x)\nfor c in ("hardware", "software", "services"):\n    v = [float(r[c]) for r in rows]\n    ax.bar(x, v, bottom=bottom, label=c)\n    bottom = [b + a for b, a in zip(bottom, v)]\nax.set_title("Revenue by segment", loc="left", fontweight="bold")\nax.legend()')
add("09-bar-many", "title Signups per month\ndata data/monthly24.csv\nbar x=month y=signups\n",
 'ax.bar([r["month"] for r in rows], [float(r["signups"]) for r in rows])\nax.set_title("Signups per month", loc="left", fontweight="bold")\nplt.setp(ax.get_xticklabels(), rotation=45, ha="right")')
add("10-scatter-height", "title Height vs weight\ndata data/heights.csv\nscatter x=height y=weight\nxlabel Height (cm)\nylabel Weight (kg)\n",
 'ax.scatter([float(r["height"]) for r in rows], [float(r["weight"]) for r in rows], alpha=0.8)\nax.set_title("Height vs weight", loc="left", fontweight="bold")\nax.set_xlabel("Height (cm)")\nax.set_ylabel("Weight (kg)")')
add("11-scatter-clusters", "title Three clusters\ndata data/clusters.csv\nscatter x=x y=y alpha=0.6\n",
 'ax.scatter([float(r["x"]) for r in rows], [float(r["y"]) for r in rows], alpha=0.6)\nax.set_title("Three clusters", loc="left", fontweight="bold")')
add("12-scatter-loglog", "title Power law\ndata data/power.csv\nscatter x=x y=y\nxlog\nylog\n",
 'ax.scatter([float(r["x"]) for r in rows], [float(r["y"]) for r in rows])\nax.set_xscale("log")\nax.set_yscale("log")\nax.set_title("Power law", loc="left", fontweight="bold")')
add("13-scatter-5k", "title 5,000 points\ndata data/big.csv\nscatter x=x y=y size=5\n",
 'ax.scatter([float(r["x"]) for r in rows], [float(r["y"]) for r in rows], s=10, alpha=0.4)\nax.set_title("5,000 points", loc="left", fontweight="bold")')
add("14-hist-latency", "title Request latency\ndata data/latency.csv\nhist x=ms bins=30\nxlabel Latency (ms)\nylabel Requests\n",
 'ax.hist([float(r["ms"]) for r in rows], bins=30)\nax.set_title("Request latency", loc="left", fontweight="bold")\nax.set_xlabel("Latency (ms)")\nax.set_ylabel("Requests")')
add("15-hist-normal", "title Score distribution\ndata data/normal.csv\nhist x=v bins=40\n",
 'ax.hist([float(r["v"]) for r in rows], bins=40)\nax.set_title("Score distribution", loc="left", fontweight="bold")')
add("16-hist-bimodal", "title Bimodal sample\ndata data/bimodal.csv\nhist x=v bins=35\n",
 'ax.hist([float(r["v"]) for r in rows], bins=35)\nax.set_title("Bimodal sample", loc="left", fontweight="bold")')
add("17-hist-two", "title Control vs treated\ndata data/two.csv\nhist x=control bins=25\nhist x=treated bins=25\n",
 'for c in ("control", "treated"):\n    ax.hist([float(r[c]) for r in rows], bins=25, alpha=0.6, label=c)\nax.set_title("Control vs treated", loc="left", fontweight="bold")\nax.legend()')
add("18-area-stacked", "title Daily traffic by channel\ndata data/traffic.csv\narea x=day y=web,mobile,api stack=1\n",
 'x = [float(r["day"]) for r in rows]\nax.stackplot(x, *[[float(r[c]) for r in rows] for c in ("web", "mobile", "api")], labels=["web", "mobile", "api"])\nax.set_title("Daily traffic by channel", loc="left", fontweight="bold")\nax.legend(loc="upper left")')
add("19-area-single", "title Weekly active users\ndata data/users.csv\narea x=week y=users\n",
 'x = [float(r["week"]) for r in rows]\ny = [float(r["users"]) for r in rows]\nax.fill_between(x, y, alpha=0.3)\nax.plot(x, y)\nax.set_title("Weekly active users", loc="left", fontweight="bold")')
add("20-area-overlay", "title Before and after\ndata data/compare.csv\narea x=x y=before,after\n",
 'x = [float(r["x"]) for r in rows]\nfor c in ("before", "after"):\n    y = [float(r[c]) for r in rows]\n    ax.fill_between(x, y, alpha=0.3)\n    ax.plot(x, y, label=c)\nax.set_title("Before and after", loc="left", fontweight="bold")\nax.legend()')
HEAT = 'cols = [c for c in rows[0] if c != "%s"]\nm = [[float(r[c]) for c in cols] for r in rows]\nim = ax.imshow(m, cmap="%s")\nax.set_xticks(range(len(cols)), cols)\nax.set_yticks(range(len(rows)), [r["%s"] for r in rows])\nfig.colorbar(im)\nax.set_title("%s", loc="left", fontweight="bold")'
add("21-heat-activity", "title Events by weekday and hour\ndata data/activity.csv\nheatmap x=hour y=day z=events\n",
 'dd = list(dict.fromkeys(r["day"] for r in rows))\nhh = list(dict.fromkeys(r["hour"] for r in rows))\nm = [[0.0] * len(hh) for _ in dd]\nfor r in rows:\n    m[dd.index(r["day"])][hh.index(r["hour"])] = float(r["events"])\nim = ax.imshow(m, cmap="viridis")\nax.set_xticks(range(len(hh)), hh)\nax.set_yticks(range(len(dd)), dd)\nfig.colorbar(im)\nax.set_title("Events by weekday and hour", loc="left", fontweight="bold")')
add("22-heat-corr", "title Feature correlation\ndata data/corr.csv\nheatmap y=feature z=f1,f2,f3,f4,f5,f6,f7,f8 cmap=div\n", HEAT % ("feature", "RdBu_r", "feature", "Feature correlation"))
add("23-heat-12x12", "title Signal grid\ndata data/grid12.csv\nheatmap y=r z=c0,c1,c2,c3,c4,c5,c6,c7,c8,c9,c10,c11 cmap=div\n", HEAT % ("r", "RdBu_r", "r", "Signal grid"))
add("24-heat-small", "title Results by team\ndata data/small.csv\nheatmap y=team z=wins,losses,draws\n", HEAT % ("team", "viridis", "team", "Results by team"))

MPL_HEAD = 'import csv\nimport matplotlib\nmatplotlib.use("Agg")\nimport matplotlib.pyplot as plt\n\nrows = list(csv.DictReader(open("data/%s")))\nfig, ax = plt.subplots(figsize=(8, 5), dpi=100)\n'
MPL_TAIL = '\nfig.tight_layout()\nfig.savefig("out/mpl-%s.png")\n'
import re
for name, plot, mpl in CH:
    csvf = re.search(r"data data/(\S+)", plot).group(1)
    open(os.path.join(S, name + ".plot"), "w").write(plot)
    open(os.path.join(M, name + ".py"), "w").write(MPL_HEAD % csvf + mpl + MPL_TAIL % name)
print("generated", len(CH), "charts")
