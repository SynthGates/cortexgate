# Windows setup

Wave 51 covers Codex and AGY. Claude Code parity is planned for v8.3.0. These instructions use an approved signed distribution. The public channel remains closed until launch approval.

1. Use Windows 11 x64, PowerShell 7 and Windows OpenSSH. Keep owner-only ACLs and use DPAPI. Check the UAC backend. Never disable UAC or grant a blanket elevation rule.
2. Obtain the installer from the reviewed CortexGate checkout. Use a trusted release URL and matching tag. Verify the signer fingerprint with your administrator. Run from the installer directory.

~~~text
pwsh -File .\install.ps1 --profile cli
cortexgate doctor
csx --version
nx --version
csx permit status
~~~

3. Choose the CLI profile for local work. Connect a provider only after checking its workspace and data policy. Run `cortexgate doctor --verify-plugins` to inspect hooks. Optional IDE extensions are a separate installation.

## One-time Cortex Permit setup

Leave Permit off unless a machine owner approves local review. Inspect `csx permit setup --dry-run --platform windows`. The installer accepts `--enable-permit` for owner-confirmed preflight. This does not supply OS credentials. Do not run the installer twice. For an existing installation use the following procedure.

Pin the independent policy signer under the DEVS project in trusted-signers.json in the Cortex config directory. Obtain a signed Tier 2 permit-policy revision for scope local:executable. Validate with `cortex-config permit-policy --file ABSOLUTE_PATH` and repeat with `--apply` only after checking exact argv and revision. Reject wildcard commands. Run `csx permit setup --confirm` once from OFF, then `csx permit verify`. A missing backend or unsupported policy must stop setup. Keep the private broker directory accessible to the owner only. Launch `cortex-secret-brokerd --permit` in a private foreground terminal. Never enter a system password into a model prompt.

## Kill switch

From OWNER_CONFIRMATION use `csx permit pause` and confirm PAUSED with `csx permit status`. After review, use `csx permit resume`. To disable, stop the foreground broker and run `csx permit uninstall --restore`. Confirm OFF. Two failed reviews latch CIRCUIT_OPEN. Follow the [owner recovery procedure](PRIVACY.md). A restart does not reset the latch.
