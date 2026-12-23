# CortexGate

SynthGates' flagship distribution packages the [Cortex Works open-source core](https://github.com/cortex-works) with a unified installer, public documentation, reproducible benchmarks and a reference app. This repository is private during development. The first public launch is planned for v8.0.0.

## Build and test

Use Rust 2024, OpenSSH with SSHSIG, Git and curl. Run `cargo build --locked` and `python3 tests/smoke.py` from this checkout. The smoke server listens only on loopback. It signs its own fixtures with a disposable key and builds a separate client. Add `--real /absolute/path/to/cortex-cli/target/release` to exercise the real demo. On macOS this also runs real nx login against a disposable loopback scope server through a test-only URL adapter, pairs two isolated Keychain identities with csx and tests import and rollback. The opt-in `--full /absolute/path/to/private-postgres-url-file` test starts actual services on a dedicated macOS test host with the fleet and model weights installed. Use a fresh disposable PostgreSQL database with pgvector. Never supply production credentials.

## Install and maintain

Run the bootstrap from a trusted checkout with `sh install.sh --profile cli` or PowerShell 7 using `./install.ps1 --profile cli`. Both bootstrap scripts verify the manager, which independently verifies the full distribution. To use a private mirror, set CORTEXGATE_RELEASE_URL and CORTEXGATE_TAG. Only HTTPS and numeric loopback fixture origins are accepted. Do not put secrets in URLs.

- `cortexgate setup --profile cli --non-interactive` installs csx, nx, cortex-config and latticed without Docker.
- `cortexgate setup --profile full` adds the local SSR server, Atlas, microd and broker binaries. Docker Compose provisions pgvector. Alternatively pass `--postgres-file PATH` with a private URL file. This runs migrations and initializes an owner only on an empty database. Existing principals are preserved. The generated owner token stays in the private gate directory. Keep that directory and all backups private. Broker activation requires an independent issuer and trusted configuration. The UI is at http://127.0.0.1:18090. Full service registration supports macOS launchd and Linux systemd user sessions.
- `cortexgate setup --profile team --team-url https://nexus.example.org --device PATH --sas CODE` reads the login token from private stdin and pairs the verified public device in the current project. Run in the authorized owner's initialized vault. Confirm the SAS out of band. Device membership persists until revoked by its owner.
- `cortexgate upgrade --tag VERSION` stages all artifacts before swapping. A unique valid macOS code signing identity is selected automatically. Use `--identity FINGERPRINT` for multiple certificates. With no identity the original signatures remain intact. The installer never modifies trust settings.
- `cortexgate backup` prints a snapshot ID. Use `cortexgate restore ID` to restore managed files. Database records and shared model caches are outside file snapshots.
- `cortexgate status --network` lists managed destinations. `cortexgate doctor --report` writes a diagnostic summary under ~/.config/cortex/gate with no config contents. `cortexgate demo` runs a verified two-call edit inside a disposable project.
- `cortexgate uninstall --restore-providers` restores managed originals. Review subsequent manual edits before uninstalling. Private backups, database volumes and shared model weights are retained to avoid data loss.

## Provider setup and calibration

1. Run `cortexgate setup providers --dry-run` to preview or `cortexgate setup providers --non-interactive` to merge settings. The interactive installer also offers this step. Codex and AGY use separate temporary config sync workspaces. Existing hooks, notes and TOML keys take precedence. The tool backs up changes under `~/.config/cortex/backups` and leaves custom skills and rules in place. Claude receives a detection notice only.
2. Run `cortexgate doctor --verify-plugins` and follow any manual steps. This checks the exact start/stop or pre/post Cortex CLI hook pair on PATH, or the provider’s local IDE extension manifest. Missing IDE integrations are reported separately. Confirm activation in your editor separately.
3. Run `cortexgate calibrate` in the project. It uses a temporary home for the configuration audit and prints a proposed runtime and disabled secret template. The graph indicator checks for a nonempty local index. Review project-specific settings with the owner. The optional `--copy` copies only the static prompt. No model runs or policy writes occur during calibration.
4. For optional OS preflight, run `cortexgate setup --enable-permit`. By default this feature is off. The CLI checks the OS authorization backend and exact read-only templates. All actual OS authorization stays with the owner. The CLI handles no OS passwords and grants no privileges. CI, delegate and deny contexts are rejected.
5. Use `python3 tests/providers.py target/debug/cortexgate /absolute/path/to/csx` to run disposable setup and rollback checks.

## Release contract

Each asset lives under BASE/TAG with a macos-aarch64, macos-x86_64, linux-x86_64 or windows-x86_64 prefix followed by a hyphen. Prefix the manifest SHA256SUMS, detached SHA256SUMS.sig and each binary. The first line of the manifest is `cortexgate-release-v1 TAG TARGET`. Remaining lines use lowercase SHA-256 hex, two spaces and the unprefixed binary name including any .exe suffix. Sign the exact bytes with the pinned Ed25519 release key using OpenSSH namespace cortexgate-release-v1. Keep the signer file and embedded bootstrap pins synchronized. A release key change requires redistribution of a trusted installer.
