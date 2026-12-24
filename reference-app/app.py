"""One local review, with no account or persistent state."""
import argparse
import html
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
from http.server import BaseHTTPRequestHandler, HTTPServer


def demo(home):
    work = home / "ledger"
    work.mkdir()
    env = {k: os.environ[k] for k in ("PATH", "SystemRoot", "WINDIR", "PATHEXT") if k in os.environ}
    env.update(HOME=str(home), USERPROFILE=str(home), TMPDIR=str(home), TEMP=str(home),
               TMP=str(home), XDG_CONFIG_HOME=str(home / "config"), APPDATA=str(home / "data"),
               LOCALAPPDATA=str(home / "local"), CSX_PERMIT_DENY="1")

    def run(*args, expect=0):
        p = subprocess.run(args, cwd=work, env=env, capture_output=True, text=True, timeout=15)
        if p.returncode != expect:
            raise RuntimeError((args[:3], p.returncode, p.stderr[:150], p.stdout[:120]))
        return p.stdout

    config = run("cortex-config", "profile", "list").strip()
    assert config
    (work / "cortex-secret.toml").write_text('[secret]\nenabled=true\n[repo.DEMO_RATE]\nmock="7"\n')
    (work / "policy.md").write_text("Apply tax once, in integer cents. Invoice total for 100 cents is 107.")
    invoice = work / "invoice.py"
    invoice.write_text("def total(cents, rate):\n    return cents\n")
    run("csx", "vc", "init")
    run("csx", "vc", "commit", "-m", "Invoice baseline")
    citation = run("csx", "ref", "import", "invoice-policy", "--file", "policy.md").strip()
    assert citation.startswith("@ref:") and len(citation) > 8
    cache = work / ".lattice/second_brain_cache.json"
    cache.write_text(json.dumps(dict(saved=int(time.time()), project="DEMO", issue="DEMO-1",
        notes=[dict(kind="failure_pattern", page_key="tax", snippet="invoicecheck requires integer cents",
                    watched_paths=["invoice.py"])])))
    failed = run("csx", "--json", "run", "--", sys.executable, "-c",
                 "raise SystemExit('invoicecheck')", expect=1)
    assert "integer cents" in failed, failed[:300]
    run("csx", "vc", "workline", "create", "--switch", "review")
    run("csx", "batch", "--verify-cmd", "csx vc status", "SUB", "invoice.py",
        "return cents", "return cents + cents * rate // 100")
    result = run("csx", "secret", "run", "--raw", "--", sys.executable, "-B", "-c",
                 "import os,invoice; assert invoice.total(100,int(os.environ['DEMO_RATE'])) == 107; print('balanced')")
    assert "balanced" in result
    run("csx", "vc", "commit", "-m", "Apply invoice tax")
    diff = run("csx", "vc", "diff", "main..review")
    assert "invoice.py" in diff
    run("csx", "vc", "workline", "switch", "main")
    assert "rate //" not in invoice.read_text()
    return {"profile": config[:120], "policy": citation[:220], "memory": "integer cents",
            "mock": "balanced", "proposal": "review → main", "diff": diff[:800], "total": 107}


def serve(data, smoke):
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path not in ("/", "/api/invoice"):
                return self.send_error(404)
            api = self.path != "/"
            body = json.dumps(data, ensure_ascii=False) if api else (
                '<!doctype html><meta charset=utf-8><title>Invoice review</title>'
                '<style>body{max-width:48rem;margin:8vh auto;background:#101927;color:#edf4fa;'
                'font:18px system-ui;padding:1rem}dt{color:#68ded6}dd{margin:8px 0 24px;white-space:pre-wrap;overflow-wrap:anywhere}</style>'
                '<h1>Invoice review · $1.07</h1><p>Local pull request preview · main unchanged</p><dl>'
                + ''.join(f'<dt>{k}</dt><dd>{html.escape(str(v))}</dd>' for k, v in data.items()) + '</dl>')
            self.send_response(200)
            self.send_header("Content-Type", ("application/json" if api else "text/html") + "; charset=utf-8")
            self.send_header("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'")
            self.end_headers()
            self.wfile.write(body.encode())

    with HTTPServer(("127.0.0.1", 0), Handler) as server:
        url = f"http://127.0.0.1:{server.server_port}"
        if not smoke:
            print(url, flush=True)
            server.serve_forever()
        else:
            threading.Thread(target=server.serve_forever, daemon=True).start()
            client = urllib.request.build_opener(urllib.request.ProxyHandler({}))
            try:
                assert json.load(client.open(url + "/api/invoice", timeout=4)) == data
                assert b"Invoice review" in client.open(url, timeout=4).read()
            finally:
                server.shutdown()


if __name__ == "__main__":
    if not __debug__ or (hasattr(os, "geteuid") and os.geteuid() == 0):
        raise SystemExit("Use ordinary unprivileged Python without -O")
    parser = argparse.ArgumentParser()
    parser.add_argument("--smoke", action="store_true")
    args = parser.parse_args()
    start = time.monotonic()
    with tempfile.TemporaryDirectory() as folder:
        serve(demo(Path(folder).resolve()), args.smoke)
    if args.smoke:
        elapsed = time.monotonic() - start
        assert elapsed < 120
        print(f"PASS · mock invoice and local review in {elapsed:.2f}s")
