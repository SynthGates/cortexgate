"""Validate a locally pinned macOS fleet without any Gate install state."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

gate = Path(__file__).resolve().parents[1] / "target/release/cortexgate"
names = "csx nx cortexgate cortex-nexus atlasd latticed cortex-microd cortex-secret-brokerd cortex-config cortex-source-host".split()
with tempfile.TemporaryDirectory() as td:
    home = Path(td).resolve()
    directory = home / ".local/bin"
    directory.mkdir(parents=True)
    manifest = home / ".config/cortex/gate/local.sha256"
    manifest.parent.mkdir(parents=True)
    def doctor(expected):
        p = subprocess.run([gate,"doctor"],env=dict(os.environ,HOME=str(home)),text=True,capture_output=True)
        assert (p.returncode == 0) == expected
        summary = json.loads(p.stdout)
        assert summary["ready"] == expected
        assert summary["permit"] == "UNMANAGED"
    doctor(False)
    for name in names:
        shutil.copy2(gate,directory/name)
    sha = hashlib.sha256(gate.read_bytes()).hexdigest()
    tag = subprocess.check_output([gate,"--version"],text=True).split()[-1]
    manifest.write_text(f"cortexgate-release-v1 v{tag} macos-{os.uname().machine.replace('aarch64','arm64')}\n" + "".join(f"{sha}  {name}\n" for name in names))
    doctor(True)
    (directory/"csx").write_bytes(b"modified")
    doctor(False)
    (directory/"csx").unlink()
    doctor(False)
