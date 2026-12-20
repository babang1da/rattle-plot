#!/usr/bin/env bash
# Regression tests for the agent-facing messages and exit codes. Usage: tests/run.sh [path/to/plot]
set -u
here=$(cd "$(dirname "$0")" && pwd); P=${1:-$here/../bin/plot}
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT; cd "$tmp"
cat > d.csv <<'CSV'
x,y,z,name
1,10,5,a
2,,7,b
3,nan,9,c
4,40,-3,d
5,50,x,e
CSV
pass=0; fail=0
# t NAME EXPECTED_EXIT "needle" SPEC
t() {
  printf '%b' "$4" > t.plot
  out=$("$P" t.plot -o t.png 2>&1); rc=$?
  if [ "$rc" = "$2" ] && { [ -z "$3" ] || printf '%s' "$out" | grep -qF -- "$3"; }; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL $1 (exit $rc, wanted $2, needle: $3)"; echo "$out" | head -5; fi
}
t "ok"            0 "wrote t.png"                       'line y=1,2,3\n'
t "typo key"      1 "did you mean \`y\`"                'data d.csv\nline x=x yy=y\n'
t "unknown col"   1 "unknown column \`yy\`"             'data d.csv\nline x=x y=yy\n'
t "unknown cmd"   1 "did you mean \`title\`"            'titel Hello\nline y=1,2,3\n'
t "bad quote"     1 "1:7: error: unterminated"          'title "oops\nline y=1,2,3\n'
t "nan"           0 "2 of 5 values are empty or NaN"    'data d.csv\nline x=x y=y\n'
t "non-numeric"   0 "not a number"                      'data d.csv\nline x=x y=z\n'
t "log<=0"        0 "cannot be drawn on a log y axis"   'data d.csv\nline x=x y=z\nylog\n'
t "outside"       0 "fall outside the axes"             'data d.csv\nscatter x=x y=y\nxlim 100 200\n'
t "mismatch"      1 "x has 3 values but y has 2"        'line x=1,2,3 y=1,2\n'
t "empty spec"    1 "no chart element"                  '# nothing\n'
t "heat+line"     1 "cannot be combined"                'line y=1,2,3\nheatmap x=1,2 y=1,2 z=3,4\n'
t "many series"   0 "only 8 distinguishable colors"     'line y=1,2,3\nline y=2,3,4\nline y=3,4,5\nline y=4,5,6\nline y=5,6,7\nline y=6,7,8\nline y=7,8,9\nline y=8,9,10\nline y=9,10,11\n'
t "cvd"           0 "look alike with"                   'line y=1,2,3 color=#d95f02 label=a\nline y=2,3,4 color=#e6550d label=b\n'
t "invisible"     0 "almost invisible"                  'theme dark\nline y=1,2,3 color=#111111 label=a\nline y=2,3,4 label=b\n'
t "clipped title" 0 "is clipped at the right edge"      'title This is an extremely long title that will certainly not fit in the width of the image at all, really\nline y=1,2,3\n'
t "inline csv"    0 "wrote"                             'csv\na,b\n1,2\n2,4\n3,9\nend\nline x=a y=b\n'
t "bad json"      1 "did you mean \`line\`"             '{"charts":[{"type":"lin","y":[1,2]}]}'
t "json ok"       0 "wrote"                             '{"title":"t","charts":[{"type":"bar","x":["a","b"],"y":[1,2]}]}'
t "date axis"     0 "wrote"                             'csv\nd,v\n2026-01-01,1\n2026-03-05,2\n2026-06-30,3\nend\nline x=d y=v\n'
t "bad date"      0 "2 of 3 x cells are dates"          'line x=2026-12-01,2026-12-xx,2026-12-10 y=1,2,3\n'
t "box groups"    0 "wrote"                             'csv\ng,v\na,1\na,2\na,3\na,4\na,9\nb,5\nb,6\nb,7\nb,8\nb,9\nend\nbox x=g y=v\n'
t "box few"       0 "has only 3 value(s)"               'csv\na,b\n1,2\n2,3\n3,5\nend\nbox y=a,b\n'
t "box x+2y"      1 "takes one y column"                'csv\ng,a,b\nx,1,2\nend\nbox x=g y=a,b\n'
t "box log<=0"    0 "cannot be drawn on a log y axis"   'csv\na\n0\n1\n2\n3\n4\n5\nend\nbox y=a\nylog\n'
# PNG signature, svg output, json summary
"$P" t.plot -o t.png >/dev/null; head -c 8 t.png | od -An -tx1 | grep -q "89 50 4e 47 0d 0a 1a 0a" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL png signature"; }
printf 'line y=1,2,3\n' > t.plot; "$P" t.plot -o t.svg >/dev/null; grep -q '^<svg' t.svg && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL svg"; }
"$P" t.plot --json -o t.png | grep -q '"y_range":\[1,3\]' && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL json summary"; }
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}\n{"jsonrpc":"2.0","id":2,"method":"tools/list"}\n{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"plot_render","arguments":{"spec":"line y=1,2,3"}}}\n' | "$P" mcp | grep -c '"result"' | grep -q 3 && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL mcp"; }
# JSON summaries: time axis ticks and box statistics
printf 'csv\nd,v\n2026-01-01,1\n2026-06-30,3\nend\nline x=d y=v\n' > t.plot; "$P" t.plot --json -o t.png | grep -q '"type":"time".*"Jan 2026"' && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL time json"; }
printf 'csv\na\n1\n2\n3\n4\n5\n6\n7\n8\n9\n100\nend\nbox y=a\n' > t.plot; "$P" t.plot --json -o t.png | grep -q '"median":5.5,"q1":3.25,"q3":7.75,"whisker_low":1,"whisker_high":9,"outliers":\[100\]' && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL box json"; }
printf 'line x=2026-12-20T09:00,2026-12-20T11:40 y=1,2\n' > t.plot; "$P" t.plot --json -o t.png | grep -q '"09:30"' && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL hour ticks"; }
echo "passed $pass, failed $fail"; [ "$fail" = 0 ]
