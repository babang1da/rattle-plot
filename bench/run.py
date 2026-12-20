#!/usr/bin/env python3
"""Benchmark plot vs matplotlib on the 24 charts in bench/plot and bench/mpl.

  PYTHONPATH=<dir with matplotlib, tiktoken> python3 bench/run.py [--plot-runs 15] [--mpl-runs 7]

Measures (whole process, cold start each time): wall time from spawn to exit, peak RSS of the child
(wait4 rusage). Also: in-process "draw only" for plot (`plot --bench N`) and for a warm matplotlib
process (scripts exec'd repeatedly in one interpreter). Token counts use tiktoken cl100k_base, a proxy
(not Claude's tokenizer). Writes bench/results.csv, bench/results.json and bench/results.md.
"""
import csv, glob, json, math, os, re, statistics, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__)); os.chdir(HERE)
PLOT = os.environ.get("PLOT_BIN", os.path.join(HERE, "..", "bin", "plot"))
PLOT_RUNS = int(sys.argv[sys.argv.index("--plot-runs") + 1]) if "--plot-runs" in sys.argv else 15
MPL_RUNS = int(sys.argv[sys.argv.index("--mpl-runs") + 1]) if "--mpl-runs" in sys.argv else 7
os.makedirs("out", exist_ok=True)
ENV = dict(os.environ); ENV.setdefault("MPLCONFIGDIR", os.path.join(HERE, "out", ".mplcfg"))
PYTHON = sys.executable

def run(cmd, env=None):
    t0 = time.perf_counter()
    p = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
    _, status, ru = os.wait4(p.pid, 0)
    dt = (time.perf_counter() - t0) * 1000
    p.returncode = os.waitstatus_to_exitcode(status)
    return dt, ru.ru_maxrss / 1024.0, p.returncode

def med(v): return statistics.median(v)
# peak RSS: each process reports its own VmHWM (wait4 rusage would inherit the harness's memory across fork)
MEMRUN = "import runpy,sys;runpy.run_path(sys.argv[1]);print('peak_rss:',[l.split()[1] for l in open('/proc/self/status') if l.startswith('VmHWM')][0])"
names = sorted(os.path.basename(p)[:-5] for p in glob.glob("plot/*.plot"))
try:
    import tiktoken; enc = tiktoken.get_encoding("cl100k_base")
    tok = lambda t: len(enc.encode(t))
except Exception:
    tok = lambda t: len(re.findall(r"\w+|[^\w\s]", t)); print("tiktoken missing: using a regex token proxy", file=sys.stderr)

# first-ever matplotlib run with an empty font cache (reported separately)
import shutil; shutil.rmtree(ENV["MPLCONFIGDIR"], ignore_errors=True)
first_dt, first_rss, _ = run([PYTHON, "mpl/%s.py" % names[0]], ENV)

rows = []
for n in names:
    run([PLOT, "plot/%s.plot" % n, "-o", "out/plot-%s.png" % n]); run([PYTHON, "mpl/%s.py" % n], ENV)  # warm file cache
    pt = []; pm = []; prss = []; mrss = []
    for _ in range(PLOT_RUNS):
        dt, rss, rc = run([PLOT, "plot/%s.plot" % n, "-o", "out/plot-%s.png" % n]); assert rc == 0, n; pt.append(dt); prss.append(rss)
    for _ in range(MPL_RUNS):
        dt, rss, rc = run([PYTHON, "mpl/%s.py" % n], ENV); assert rc == 0, n; pm.append(dt); mrss.append(rss)
    prss2 = int(re.search(r"peak_rss: (\d+)", subprocess.run([PLOT, "plot/%s.plot" % n, "-o", "out/plot-%s.png" % n, "--stats"], capture_output=True, text=True).stdout).group(1)) / 1024.0
    mrss2 = int(re.search(r"peak_rss: (\d+)", subprocess.run([PYTHON, "-c", MEMRUN, "mpl/%s.py" % n], capture_output=True, text=True, env=ENV).stdout).group(1)) / 1024.0
    prss = [prss2]; mrss = [mrss2]
    ps = open("plot/%s.plot" % n).read(); ms = open("mpl/%s.py" % n).read()
    inproc = subprocess.run([PLOT, "plot/%s.plot" % n, "--bench", "30"], capture_output=True, text=True).stdout
    draw_plot = float(re.search(r"bench: ([\d.]+) ms", inproc).group(1))
    rows.append(dict(chart=n, plot_ms=med(pt), mpl_ms=med(pm), speedup=med(pm) / med(pt), plot_rss_mb=med(prss), mpl_rss_mb=med(mrss),
                     plot_png_kb=os.path.getsize("out/plot-%s.png" % n) / 1024, mpl_png_kb=os.path.getsize("out/mpl-%s.png" % n) / 1024,
                     plot_tokens=tok(ps), mpl_tokens=tok(ms), plot_draw_ms=draw_plot))
    print("%-22s plot %6.1f ms  mpl %7.1f ms  x%-5.0f rss %4.1f vs %5.1f MB  tokens %3d vs %3d" % (n, rows[-1]["plot_ms"], rows[-1]["mpl_ms"], rows[-1]["speedup"], rows[-1]["plot_rss_mb"], rows[-1]["mpl_rss_mb"], rows[-1]["plot_tokens"], rows[-1]["mpl_tokens"]), flush=True)

# warm matplotlib: import once, exec every script N times in this process, savefig included
warm_code = r'''
import sys, time, glob, os, json, statistics
import matplotlib; matplotlib.use("Agg")
import matplotlib.pyplot as plt
res = {}
names = sorted(os.path.basename(p)[:-3] for p in glob.glob("mpl/*.py"))
for n in names:
    src = open("mpl/%s.py" % n).read()
    exec(compile(src, n, "exec"), {}); plt.close("all")
    ts = []
    for _ in range(int(sys.argv[1])):
        t = time.perf_counter(); exec(compile(src, n, "exec"), {}); ts.append((time.perf_counter() - t) * 1000); plt.close("all")
    res[n] = statistics.median(ts)
print(json.dumps(res))
'''
warm = json.loads(subprocess.run([PYTHON, "-c", warm_code, "7"], capture_output=True, text=True, env=ENV).stdout)
for r in rows: r["mpl_warm_ms"] = warm[r["chart"]]

gm = lambda v: math.exp(sum(math.log(x) for x in v) / len(v))
S = dict(
    charts=len(rows), plot_runs=PLOT_RUNS, mpl_runs=MPL_RUNS,
    speedup_geomean=gm([r["speedup"] for r in rows]), speedup_median=med([r["speedup"] for r in rows]), speedup_min=min(r["speedup"] for r in rows), speedup_max=max(r["speedup"] for r in rows),
    speedup_total=sum(r["mpl_ms"] for r in rows) / sum(r["plot_ms"] for r in rows),
    plot_ms_median=med([r["plot_ms"] for r in rows]), mpl_ms_median=med([r["mpl_ms"] for r in rows]),
    mem_ratio_geomean=gm([r["mpl_rss_mb"] / r["plot_rss_mb"] for r in rows]), plot_rss_mb_median=med([r["plot_rss_mb"] for r in rows]), mpl_rss_mb_median=med([r["mpl_rss_mb"] for r in rows]),
    tokens_plot_median=med([r["plot_tokens"] for r in rows]), tokens_mpl_median=med([r["mpl_tokens"] for r in rows]),
    draw_only_plot_ms_median=med([r["plot_draw_ms"] for r in rows]), draw_only_mpl_warm_ms_median=med([r["mpl_warm_ms"] for r in rows]),
    draw_only_ratio_geomean=gm([r["mpl_warm_ms"] / r["plot_draw_ms"] for r in rows]),
    mpl_first_run_empty_cache_ms=first_dt, python_startup_import_ms=None)
imp = [run([PYTHON, "-c", "import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot"], ENV)[0] for _ in range(7)]
S["python_matplotlib_import_ms_median"] = med(imp)
nop = [run([PYTHON, "-c", "pass"], ENV)[0] for _ in range(7)]; S["python_bare_startup_ms_median"] = med(nop)
with open("results.csv", "w", newline="") as f:
    wr = csv.DictWriter(f, fieldnames=list(rows[0].keys())); wr.writeheader()
    for r in rows: wr.writerow({k: (round(v, 2) if isinstance(v, float) else v) for k, v in r.items()})
json.dump(dict(summary=S, charts=rows, python=sys.version.split()[0], platform=os.uname().sysname + " " + os.uname().release), open("results.json", "w"), indent=1)
print(json.dumps(S, indent=1))
