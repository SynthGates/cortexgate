# Contributing to CortexGate

Start with a single reproducible issue. Work in a dedicated workline and keep the change small. Include a regression test, document changes to trust boundaries and run the following checks from the root.

~~~sh
cargo fmt --all -- --check
cargo test --locked
csx vc diff
~~~

Use disposable data and isolated services. Review the diff for local paths or credentials and submit a proposal with the issue key, verification commands and results. Update generated references at their source. See [reference generation](docs/GENERATING.md).
