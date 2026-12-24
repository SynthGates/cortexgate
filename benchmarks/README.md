# Reproduce a paired cost audit

Run python3 benchmarks/replay.py from the distribution root. This replays all twelve numeric usage records from the archived v7.6.3 UAT-92 cold ledger. It makes no model calls. This is historical evidence, not a forecast or a new measurement of 7.7.0.

For a fresh run, use the cold763.py verifier in the matching cortex-atlas scripts/uat_team checkout. Use the same task, clean source snapshot, provider and model settings for each Standard and csx pair. Keep every first attempt, including failures. Record uncached input as fresh, cache reads as cached, generated tokens as output and model turns as turns. Use the same twelve keys as usage.json in a new file and run python3 benchmarks/replay.py FILE. Never include prompts, credentials or transcripts. Compare test success and escapes separately before attributing a saving.

Each task costs fresh + 0.1 × cached + 5 × output. Savings are one minus total csx units divided by total Standard units per provider. These weights measure relative consumption, not currency.

The included ledger yields 4.56% lower weighted usage on AGY and 25.56% on Codex. Codex task B cost more with csx. The totals do not imply a win on every task.
