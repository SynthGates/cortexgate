# Rebuild the references

Use the same release of csx, nx and cortexgate on PATH. In the Cortex Nexus checkout run the offline catalog example and save its stdout. The example registers the Atlas extension on a lazy database pool. No production connection is needed.

~~~sh
cargo run --locked --offline -p nexus-mcp --example catalog > catalog.json
python3 scripts/generate_reference.py . catalog.json docs
~~~

Copy CLI.md, HTTP.md, MCP.md and tools.json from docs into the other release checkouts. Check generated diffs before shipping. Deployment-specific URL defaults are omitted. The CLI guide walks clap subcommands. Commands that parse trailing arguments internally require their own usage examples.
