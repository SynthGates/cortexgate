"""Isolated macOS smoke with real csx and passive provider fixtures."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

def smoke(home, gate, source):
    tools = home / ".local/bin"
    tools.mkdir(parents=True)
    csx = tools / "csx"
    shutil.copy2(source, csx)
    env = dict(HOME=str(home), PATH=f"{tools}:/usr/bin:/bin", USERPROFILE=str(home))

    def run(*args, ok=True, binary=gate, **extra):
        p = subprocess.run([binary, *args], cwd=home, env=env | extra,
                           capture_output=True, text=True, timeout=45)
        assert (p.returncode == 0) == ok, (args, p.stderr[:300], p.stdout[:100])
        return p.stdout + p.stderr

    def snapshot():
        return {p: p.read_bytes() for p in home.rglob("*") if p.is_file()
                and "Library" not in p.parts and p != csx}

    for n in ("codex", "agy", "claude"):
        p = tools / n
        p.write_text("""#!/bin/sh
case "$*" in
--version) echo tool 1.2.3 ;;
--help|"exec --help") echo help ;;
"login status"|"login --status") echo DO_NOT_PRINT ;;
*) exit 9 ;;
esac
""")
        p.chmod(0o700)
    original = {
        ".codex/AGENTS.md": "keep my notes\n",
        ".codex/hooks.json": '{"custom":1,"hooks":{"Stop":[{"other":2}]}}',
        ".gemini/GEMINI.md": "keep my rules",
        ".config/cortex/delegates.toml": "# keep\ncustom = 4\n",
        ".config/cortex/local.machine.toml": "custom = 1\n",
    }
    for n, text in original.items():
        p = home / n
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    base = snapshot()
    run("setup", "providers", "--dry-run")
    run("setup", "--enable-permit", CSX_PERMIT_DENY="1", ok=False)
    assert snapshot() == base
    report = run("setup", "providers", "--non-interactive")
    for n in ("codex 1.2.3", "agy 1.2.3", "Claude 1.2.3", "login OK", "180s", "50s"):
        assert n in report, report
    assert "DO_NOT_PRINT" not in report
    for n in original:
        assert "keep" in (home / n).read_text() or "custom" in (home / n).read_text()
    assert len(json.loads((home / ".codex/hooks.json").read_text())["hooks"]["Stop"]) == 2
    assert (home / ".gemini/config/skills/cortex-source/SKILL.md").is_file()
    assert "OFF" in run("permit", "status", binary=csx)
    after = snapshot()
    assert "unchanged" in run("setup", "providers")
    assert snapshot() == after
    checked = run("doctor", "--verify-plugins")
    assert checked.count("Cortex CLI hooks configured") == 2
    assert "IDE extension not detected" in checked
    hooks = home / ".gemini/config/hooks.json"
    saved = hooks.read_bytes()
    hooks.write_bytes(saved.replace(b"csx hook pre-tool", b"echo csx hook pre-tool"))
    assert "missing or incomplete" in run("doctor", "--verify-plugins", ok=False)
    run("calibrate", ok=False)
    hooks.write_bytes(saved)
    for name in ("openai.chatgpt", "google.geminicodeassist"):
        p = home / ".vscode/extensions" / name / "package.json"
        p.parent.mkdir(parents=True)
        publisher, ext = name.split(".")
        p.write_text(json.dumps(dict(name=ext, publisher=publisher, version="1.0")))
    run("doctor", "--verify-plugins")
    before = snapshot()
    draft = run("calibrate")
    assert all(x in draft for x in ("Draft Calibration Diff", "provider_runtime.agy",
                                     "cortex-secret.toml", "explicit owner approval"))
    assert snapshot() == before
    print("PASS detection, custom hooks, dry run, idempotence, plugin gate, draft only")
    if sys.platform == "darwin":
        key = home / "Library/Keychains/login.keychain-db"
        key.parent.mkdir(parents=True, exist_ok=True)
        (home / "Library/Preferences").mkdir(exist_ok=True)
        run("create-keychain", "-p", "", str(key), binary="/usr/bin/security")
        assert str(key) in run("default-keychain", binary="/usr/bin/security")
        policy = home / ".config/cortex/permit.json"
        policy.write_text("{}")
        (home / ".codex/rules/csx.rules").unlink()
        run("setup", "--enable-permit", ok=False)
        assert not (home / ".codex/rules/csx.rules").exists()
        policy.unlink()
        # Prove setup rolls back without a signed allowlist, then use a
        # disposable signer trusted only by this fixture's isolated HOME.
        run("setup", "--enable-permit", ok=False)
        assert not policy.exists()
        import hashlib, time
        from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
        shutil.copy2(os.environ.get("LATTICED_BIN", Path.home()/".local/bin/latticed"), tools/"latticed")
        key = Ed25519PrivateKey.generate()
        config = policy.parent
        (config/"trusted-signers.json").write_text(json.dumps({"DEVS":{"fixture":key.public_key().public_bytes_raw().hex()}}))
        def canonical(value):
            return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()
        content = {"tier":2,"allow":[["/usr/bin/id","-u"]]}
        meta = dict(config_set_id="permit-policy",project_id="DEVS",revision=1,
                    target_scope="local:executable",signer_id="fixture",expires_at=int(time.time())+300)
        digest = hashlib.sha256(canonical(content)).hexdigest()
        meta["signature"] = key.sign(canonical(dict(meta,content_sha256=digest))).hex()
        signed = config/"permit-policy.toml"
        signed.write_text("".join(f"{k} = {json.dumps(v)}\n" for k,v in meta.items()) +
                          '[content]\ntier=2\nallow=[["/usr/bin/id","-u"]]\n')
        signed.chmod(0o600)
        verified = run("setup", "--enable-permit")
        assert "preflight verified" in verified
        snap = verified.split("Backup ")[1].splitlines()[0]
        run("restore", snap)
        assert not policy.exists()
        assert (home / ".codex/hooks.json").exists()
        run("setup", "--enable-permit")
        run("permit", "precheck", "/usr/bin/id", "-u", binary=csx)
        for args in [("id", "-u"), ("/usr/bin/id", "-u", "extra"), ("/bin/sh", "-c")]:
            run("permit", "precheck", *args, binary=csx, ok=False)
        for var in ["CSX_PERMIT_DENY", "CSX_DELEGATE_DEPTH", "CI"]:
            run("permit", "verify", binary=csx, ok=False, **{var: "1"})
        print("PASS isolated macOS Keychain, preflight, exact templates, deny, rollback")
    run("doctor", "--report")
    run("uninstall", "--restore-providers")
    assert all(p.read_bytes() == v for p, v in base.items())
    assert not (home / ".config/cortex/permit.json").exists()
    hooks = home / ".codex/hooks.json"
    hooks.unlink()
    hooks.symlink_to(home / ".codex/AGENTS.md")
    run("setup", "providers", ok=False)
    assert (home / ".codex/AGENTS.md").read_text() == original[".codex/AGENTS.md"]
    print("PASS provider restoration and symlink refusal")


def test_providers():
    gate = Path(os.getenv("CORTEXGATE_BIN", Path(__file__).resolve().parents[1]/"target/release/cortexgate"))
    source = Path(os.environ["CSX_BIN"]) if "CSX_BIN" in os.environ else Path(shutil.which("csx") or "csx")
    with tempfile.TemporaryDirectory() as tmp:
        smoke(Path(tmp).resolve(), gate.resolve(strict=True), source.resolve(strict=True))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        smoke(Path(tmp).resolve(), Path(sys.argv[1]).resolve(strict=True), Path(sys.argv[2]).resolve(strict=True))
