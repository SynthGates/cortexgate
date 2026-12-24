# Distribution checks

The manifests pin the published `v8.0.0` `cortexgate` release artifacts across `macos-arm64`, `linux-x86_64`, `linux-aarch64`, and `windows-x86_64`. Every release manifest is signed with the `cortex-release` Ed25519 key in `release.signers` and verified before installation.

For a private signed mirror, set CORTEXGATE_RELEASE_URL to its HTTPS download base and CORTEXGATE_TAG to the signed version. The scripts request TAG/OS-ARCH-SHA256SUMS, its .sig and OS-ARCH-cortexgate (with .exe on Windows). Run sh install.sh --profile cli or pwsh -File install.ps1 --profile cli. Append --enable-permit only for explicit owner preflight. A missing signature, mismatched target or wrong binary hash must halt setup.

On Apple silicon inspect [the Homebrew formula](../Formula/cortexgate.rb). On Windows x64 use the [portable Winget manifest](windows/winget/SynthGates.CortexGate.yaml) or [Scoop manifest](windows/scoop/cortexgate.json). These install the manager only. Run cortexgate doctor before configuring providers.

## Native inference with Compose

Stage a verified Linux cortex-microd executable at runtime/cortex-microd, executable by the container user. Mount its prepared, checksum-verified models under runtime/models. Run docker compose config and docker compose up -d. The process runs as UID 10001 without network access. Attach trusted clients to the runtime volume as the same UID and set CORTEX_MICROD_SOCKET=/run/cortex/private/microd.sock. The HTTP listener remains on container loopback. Stop the process with docker compose down. Remove the private runtime volume only after all clients have disconnected.
