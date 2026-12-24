# CortexGate

SynthGates distribution hub · v8.0.0

Install the Cortex engines, review their trust boundaries and try an invoice change on your own machine.

~~~mermaid
flowchart LR
  A["Signed artifacts"] --> B["CortexGate"]
  B --> C["Codex and AGY"]
~~~

## Try the two-minute starter

With Python 3.10+, csx, cortex-config and latticed on PATH, run `python3 reference-app/app.py`. Open the printed loopback URL to review a tax fix. Stop with Ctrl+C. [How it works](reference-app/README.md) · [Benchmark replay](benchmarks/README.md) · [Installation channels](installers/README.md)

## First check

~~~sh
cortexgate doctor
~~~

## Documentation

- Set up [macOS](docs/macOS.md), [Ubuntu](docs/Ubuntu.md) or [Windows](docs/Windows.md), including optional Permit and the kill switch.
- Look up [CLI commands](docs/CLI.md), [MCP tools](docs/MCP.md) and [HTTP routes](docs/HTTP.md).
- Review [privacy boundaries](docs/PRIVACY.md), [security reporting](SECURITY.md), [contributing](CONTRIBUTING.md) and [license terms](LICENSE).

Wave 51 supports Codex and AGY across these platforms. Claude Code parity is scheduled for v8.3.0.
