"""Offline release verification. Build a disposable copy with an ephemeral signing key."""

import argparse, functools, hashlib, http.server, json, os, platform, shutil, subprocess as sp, tempfile, threading
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = (
    platform.system().lower().replace("darwin", "macos")
    + "-"
    + platform.machine().lower().replace("arm64", "aarch64")
).replace("macos-aarch64", "macos-arm64")


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a):
        pass


def call(*cmd, ok=True, data="", **kwargs):
    r = sp.run(cmd, text=True, input=data, capture_output=True, timeout=240, **kwargs)
    if (r.returncode == 0) != ok:
        raise AssertionError((cmd[:2], r.returncode, r.stderr[:350]))
    return r.stdout


def clean_install(tmp, shell, env):
    home = tmp / "fresh user"
    home.mkdir()
    tools = tmp / "passive"
    tools.mkdir()
    for name in ("agy", "codex"):
        probe = tools / name
        probe.write_text("""#!/bin/sh
case "$*" in
--version) echo 1.2.3 ;;
--help|"exec --help") echo help ;;
"login status"|"login --status") echo private_probe_canary ;;
*) exit 9 ;;
esac
""")
        probe.chmod(0o700)
    env = dict(env, HOME=str(home), USERPROFILE=str(home),
               PATH=f"{home}/.local/bin:{tools}:/usr/bin:/bin")
    call("sh", shell, "--non-interactive", cwd=home, env=env)
    gate = home / ".local/bin/cortexgate"

    def run(*args):
        return call(gate, *args, cwd=home, env=env)

    assert "Already verified" in run("setup", "--non-interactive")
    old = home / ".codex/AGENTS.md"
    old.parent.mkdir(exist_ok=True)
    original = b"fixture.user@example.invalid private_config_canary\r\n"
    old.write_bytes(original)
    assert "private_probe_canary" not in run("setup", "providers")
    assert run("doctor", "--verify-plugins").count("Cortex CLI hooks configured") == 2

    def snapshot():
        return {p: hashlib.sha256(p.read_bytes()).digest()
                for p in home.rglob("*") if p.is_file()}

    before = snapshot()
    assert "Draft Calibration Diff" in run("calibrate")
    assert snapshot() == before
    run("demo")
    out = run("doctor", "--report")
    report = (home / ".config/cortex/gate/diagnostics.json").read_text()
    assert json.loads(report)["ready"]
    for marker in ("private_probe_canary", "private_config_canary",
                   "fixture.user@example.invalid", str(home)):
        assert marker not in report + out
    run("uninstall", "--restore-providers")
    assert old.read_bytes() == original and not gate.exists()
    assert not (home / ".gemini/config/hooks.json").exists()
    print("PASS clean install, plugins, draft-only, demo, redaction and byte restoration")


def smoke(tmp, args):
    base = tmp / "build"
    base.mkdir()
    for n in ["Cargo.toml", "Cargo.lock", "install.sh", "release.signers"]:
        shutil.copy2(ROOT / n, base / n)
    shutil.copytree(ROOT / "src", base / "src")
    key = tmp / "key"
    call("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", key)
    signer = "cortex-release " + " ".join((tmp / "key.pub").read_text().split()[:2])
    p = base / "release.signers"
    shell = base / "install.sh"
    shell.write_text(shell.read_text().replace(p.read_text().strip(), signer))
    p.write_text(signer + "\n")
    build = ROOT / "target/smoke"
    call("cargo", "build", "--locked", "--offline", "--target-dir", build, cwd=base)
    gate = tmp / "cortexgate"
    shutil.copy2(build / "debug/cortexgate", gate)
    web = tmp / "web"
    web.mkdir()
    server = http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0), functools.partial(Quiet, directory=web)
    )
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = "http://127.0.0.1:" + str(server.server_port)
    real = Path.home()
    home = tmp / "user profile"
    home.mkdir()
    env = {
        "HOME": str(home),
        "PATH": os.environ["PATH"],
        "CORTEXGATE_RELEASE_URL": url,
        "CORTEXGATE_TAG": "v1",
    }

    def run(*cmd, **kw):
        return call(gate, *cmd, env=env, cwd=home, **kw)

    def release(tag, overrides=None, extra_name=None):
        folder = web / tag
        folder.mkdir()
        hashes = [f"cortexgate-release-v1 {tag} {TARGET}"]

        def asset(n):
            return folder / (TARGET + "-" + n)

        for name in [
            "cortexgate",
            "csx",
            "nx",
            "latticed",
            "cortex-config",
            "nexus-server",
            "atlasd",
            "cortex-secret-brokerd",
            "cortex-microd",
        ]:
            dest = asset(name)
            value = (overrides or {}).get(name)
            if name == "cortexgate":
                shutil.copyfile(gate, dest)
            elif value is not None:
                dest.write_text("#!/bin/sh\nset -eu\n" + value + "\n")
            elif args.full or (args.real and name in ("csx", "nx")):
                src = (
                    args.real / name
                    if args.real and name in ("csx", "nx")
                    else real / ".local/bin" / name
                )
                if name == "cortex-microd":
                    src = real / ".local/share/cortex/microd" / name
                shutil.copyfile(src, dest)
            else:
                dest.write_text("#!/bin/sh\necho fixture-" + tag + "\n")
            hashes.append(hashlib.sha256(dest.read_bytes()).hexdigest() + "  " + name)
        if extra_name is not None:
            hashes.append("0" * 64 + "  " + extra_name)
        asset("SHA256SUMS").write_text("\n".join(hashes) + "\n")
        call(
            "ssh-keygen",
            "-Y",
            "sign",
            "-f",
            key,
            "-n",
            "cortexgate-release-v1",
            asset("SHA256SUMS"),
        )
        return asset

    if args.full:
        release("v1")
        models = home / ".local/share/cortex/microd/models"
        shutil.copytree(real / ".local/share/cortex/microd/models", models)
        try:
            run(
                "setup",
                "--url",
                url,
                "--tag",
                "v1",
                "--profile",
                "full",
                "--postgres-file",
                args.full,
            )
            assert "18090" in run("status", "--network")
            run("doctor")
            print(
                "PASS full local, existing PG, native services and verified microd weights"
            )
        finally:
            if (home / ".config/cortex/gate/state.json").exists():
                run("uninstall", "--restore-providers")
        return
    asset = release("v1")
    (home / ".zshrc").write_text("export CUSTOM=1\n")
    run("setup", "--dry-run")
    assert not (home / ".config").exists()
    call("sh", shell, "--profile", "cli", cwd=home, env=env)
    exe = home / ".local/bin/csx"
    original = exe.read_bytes()
    assert "Already verified" in run("setup")
    assert (home / ".zshrc").read_text().count("CortexGate PATH") == 1
    if args.real:
        run("demo")
    run("upgrade", "--identity", "0000000000000000000000000000000000000000", ok=False)
    assert exe.read_bytes() == original
    snap = run("backup").split()[-1]

    def failure(tag):
        run("upgrade", "--tag", tag, ok=False)
        assert exe.read_bytes() == original and "v1" in run("status")

    release("v8", extra_name="..")
    failure("v8")
    release("v9", extra_name="../unexpected")
    failure("v9")
    # A symlink in a late destination must abort before any earlier swap.
    binaries = list(exe.parent.iterdir())
    before = {p: (p.stat().st_ino, p.read_bytes()) for p in binaries}
    victim = exe.parent / "nx"
    saved = tmp / "saved-nx"
    victim.rename(saved)
    try:
        victim.symlink_to(saved)
        release("v10", {"csx": "echo changed"})
        run("upgrade", "--tag", "v10", ok=False)
        assert victim.is_symlink()
        run("status", ok=False)
    finally:
        victim.unlink()
        saved.rename(victim)
    assert "v1" in run("status")
    assert all((p.stat().st_ino, p.read_bytes()) == old for p, old in before.items())
    print("PASS signed invalid asset names and pre-swap symlink refusal")
    release("v2")("SHA256SUMS").write_text("corrupted")
    failure("v2")
    release("v3")("csx").write_text("corrupted")
    failure("v3")
    release("v4", {"csx": "exit 9"})
    failure("v4")
    release("v5", {"csx": "echo refreshed"})
    run("upgrade", "--tag", "v5")
    assert exe.read_bytes() != original
    run("restore", snap)
    assert exe.read_bytes() == original
    run("doctor", "--report")
    assert json.loads((home / ".config/cortex/gate/diagnostics.json").read_text())[
        "ready"
    ]
    run("uninstall", "--restore-providers")
    assert not exe.exists() and (home / ".zshrc").read_text() == "export CUSTOM=1\n"
    print(
        "PASS cli, signed shell bootstrap, dry run, rerun, signature, checksum, rollback, upgrade, backup, restore, doctor, uninstall"
    )
    if args.real:
        clean_install(tmp, shell, env)
    release(
        "v6",
        {
            "nx": '''if [ "$1" = --version ]; then echo nx; exit; fi
[ "$1 $2" = "auth login" ] && [ "$5" = --token-stdin ]
read -r test_input
[ "$test_input" = fixture ]
mkdir -p "$HOME/.config/cortex"
echo fixture-session >"$HOME/.config/cortex/nexus.json"''',
            "csx": """if [ "$1" = --version ]; then echo csx; exit; fi
[ "$1 $2 $3" = "secret device pair" ]
[ "$5" = confirmed ]""",
        },
    )
    device = home / "public.json"
    device.write_text("{}")
    login = home / ".config/cortex/nexus.json"
    login.write_text("user-config")
    flags = [
        "setup",
        "--profile",
        "team",
        "--tag",
        "v6",
        "--url",
        url,
        "--team-url",
        "https://example.invalid",
        "--device",
        device,
        "--sas",
    ]
    run(*flags, "incorrect", data="fixture\n", ok=False)
    assert login.read_text() == "user-config" and not exe.exists()
    run(*flags, "confirmed", data="fixture\n")
    assert "example.invalid" in run("status", "--network")
    assert "fixture-session" in login.read_text()
    run("uninstall", "--restore-providers")
    assert login.read_text() == "user-config"
    print("PASS team login and SAS adapters, failed pairing rollback and restore")
    if args.real and platform.system() == "Darwin":
        from team import exercise
        exercise(tmp, home, args.real.resolve(), release, run, flags, env)
    server.shutdown()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--real", type=Path, help="absolute path to built csx and nx binaries"
    )
    parser.add_argument(
        "--full",
        type=Path,
        help="opt-in disposable existing PG URL file for isolated host service test",
    )
    with tempfile.TemporaryDirectory() as tmp:
        smoke(Path(tmp).resolve(), parser.parse_args())
