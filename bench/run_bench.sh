#!/usr/bin/env sh
set -eu

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
BIN="${ROOT_DIR}/target/release/slide-deck-skill"

if [ ! -x "$BIN" ]; then
  echo "Release binary missing; building..." >&2
  (cd "$ROOT_DIR" && cargo build --release --bin slide-deck-skill)
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

"$BIN" init "Benchmark Deck" --template demo --theme obsidian --out "${TMP_DIR}/deck.md" >/dev/null 2>&1

python3 - "$BIN" "${TMP_DIR}/deck.md" "${TMP_DIR}/out.html" <<'PY'
import statistics, subprocess, sys, time

bin_path, deck_path, out_html = sys.argv[1], sys.argv[2], sys.argv[3]
deck_text = open(deck_path, "r", encoding="utf-8").read()

def bench_cmd(args, runs=15):
    times = []
    # warmup
    subprocess.run([bin_path] + args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    for _ in range(runs):
        t0 = time.perf_counter()
        subprocess.run([bin_path] + args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
        times.append((time.perf_counter() - t0) * 1000.0)
    med = statistics.median(times)
    ops = 1000.0 / med if med > 0 else 0.0
    return med, ops

def bench_python_build(runs=15):
    # Minimal stdlib Python Markdown-to-HTML slide splitter baseline (in-process overhead + HTML wrap)
    import html, re
    times = []
    for _ in range(runs):
        t0 = time.perf_counter()
        slides = deck_text.split("\n---\n")
        rendered = []
        for s in slides:
            escaped = html.escape(s)
            escaped = re.sub(r"^##\s+(.+)$", r"<h2>\1</h2>", escaped, flags=re.M)
            rendered.append(f"<section>{escaped}</section>")
        _doc = "<!doctype html><html><body>" + "".join(rendered) + "</body></html>"
        times.append((time.perf_counter() - t0) * 1000.0)
    return statistics.median(times)

b_med, b_ops = bench_cmd(["build", deck_path, "--theme", "obsidian", "--out", out_html])
a_med, a_ops = bench_cmd(["audit", deck_path, "--format", "json"])
g_med, g_ops = bench_cmd(["preview", deck_path, "--theme", "swiss"])
s_med, s_ops = bench_cmd(["preview", deck_path, "--slide", "2", "--theme", "blueprint"])

# Also measure Python subprocess startup + stdlib parse/HTML emit for fair CLI-vs-CLI comparison
py_cli_times = []
py_snippet = (
    "import html,re,sys;t=open(sys.argv[1]).read();"
    "s=[f'<section>{html.escape(x)}</section>' for x in t.split('\\n---\\n')];"
    "open(sys.argv[2],'w').write('<!doctype html>'+''.join(s))"
)
for _ in range(15):
    t0 = time.perf_counter()
    subprocess.run([sys.executable, "-c", py_snippet, deck_path, out_html + ".py.html"], check=True)
    py_cli_times.append((time.perf_counter() - t0) * 1000.0)
py_cli_med = statistics.median(py_cli_times)

print(f"build_ms={b_med:.2f} build_ops={b_ops:.0f} py_cli_ms={py_cli_med:.2f} speedup={py_cli_med/b_med:.2f}x")
print(f"audit_ms={a_med:.2f} audit_ops={a_ops:.0f}")
print(f"grid_svg_ms={g_med:.2f} grid_svg_ops={g_ops:.0f}")
print(f"slide_svg_ms={s_med:.2f} slide_svg_ops={s_ops:.0f}")
PY
