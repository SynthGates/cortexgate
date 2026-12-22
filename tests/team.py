"""macOS only. Two disposable identities and a synthetic scope endpoint."""
import json
import os
import pty
import re
import shlex
import subprocess
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer


class Scope(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_POST(self):
        data = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        if (self.path != "/mcp" or data["params"]["name"] != "nexus_scope"
                or self.headers.get("Authorization") != "Bearer fixture"):
            self.send_error(403)
            return
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(b'{"jsonrpc":"2.0","id":1,"result":{"projects":[]}}')


def isolated(home):
    home.mkdir(exist_ok=True)
    env = {"HOME": str(home), "PATH": "/usr/bin:/bin", "TMPDIR": str(home)}
    key = home / "Library/Keychains/login.keychain-db"
    key.parent.mkdir(parents=True, exist_ok=True)
    (home / "Library/Preferences").mkdir(exist_ok=True)
    def security(*args):
        return subprocess.check_output(["/usr/bin/security", *args], env=env,
                                       text=True, timeout=10)
    security("create-keychain", "-p", "", key)
    if not all(str(key) in security(op) for op in ("default-keychain", "list-keychains")):
        raise RuntimeError("No isolated keychain")
    if any(str(key) not in row for row in security("list-keychains", "-d", "user").splitlines() if row.strip()):
        raise RuntimeError("Unexpected keychain in test search list")
    security("unlock-keychain", "-p", "", key)
    return env


def devices(tmp, owner, csx):
    peer = tmp / "peer"
    owner_env, peer_env = isolated(owner), isolated(peer)
    (owner / "cortex-secret.toml").write_text("[secret]\nenabled = true\n")
    master, slave = pty.openpty()
    try:
        # Never print or save the disposable vault's recovery material.
        subprocess.run([csx, "secret", "init"], cwd=owner, env=owner_env,
                       stdout=slave, stdin=subprocess.DEVNULL, timeout=15, check=True)
    finally:
        os.close(slave)
        os.close(master)
    public = subprocess.run([csx, "secret", "device", "public"], cwd=peer, env=peer_env,
                            capture_output=True, text=True, check=True, timeout=15)
    device = tmp / "peer-public.json"
    device.write_text(public.stdout)
    sas = re.search(r"SAS (\d{6})", public.stderr).group(1)
    vault, = (owner / ".cortex-secret").glob("*/vault.json")
    return device, sas, vault, owner_env, peer_env



def exercise(tmp, home, binaries, release, run, flags, env):
    csx, nx = binaries / "csx", binaries / "nx"
    device, sas, vault, owner_env, peer_env = devices(tmp, home, csx)
    env.update(owner_env)
    login = home / ".config/cortex/nexus.json"
    prior = login.read_bytes()
    prior_vault = vault.read_bytes()
    with HTTPServer(("127.0.0.1", 0), Scope) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        endpoint = f"http://127.0.0.1:{server.server_port}"
        # Only replace the synthetic HTTPS address in the test asset.
        # Both the production HTTPS gate and nx's transport stay unchanged.
        wrapper = f"""if [ "$1" = --version ]; then exec {shlex.quote(str(nx))} --version; fi
[ "$#" = 5 ] && [ "$1 $2 $3 $4 $5" = "auth login --url https://example.invalid --token-stdin" ] || exit 9
exec {shlex.quote(str(nx))} auth login --url {endpoint} --token-stdin
"""
        release("v7", {"nx": wrapper})
        args = ["v7" if item == "v6" else item for item in flags]
        args[-2] = device
        bad = "000000" if sas != "000000" else "000001"
        run(*args, sas, data="invalid\n", ok=False)
        assert login.read_bytes() == prior and vault.read_bytes() == prior_vault
        run(*args, bad, data="fixture\n", ok=False)
        assert login.read_bytes() == prior and vault.read_bytes() == prior_vault
        assert not (home / ".local/bin/csx").exists()
        run(*args, sas, data="fixture\n")
        assert json.loads(login.read_text())["url"] == endpoint
        assert login.stat().st_mode & 0o077 == 0
        assert json.loads(device.read_text()) in json.loads(vault.read_text())["devices"]
        subprocess.run([csx, "secret", "device", "import", vault], env=peer_env,
                       cwd=tmp / "peer", timeout=15, check=True)
        run("doctor", "--report")
        assert "fixture" not in (home / ".config/cortex/gate/diagnostics.json").read_text()
        run("uninstall", "--restore-providers")
        assert login.read_bytes() == prior
        server.shutdown()
    print("PASS real nx login via loopback scope, two Keychains, actual csx SAS and import, rejected token and SAS rollback")
