# Review an invoice fix

Run python3 reference-app/app.py --smoke from the repo root. Remove --smoke to inspect the invoice and /api/invoice on loopback. Requires ordinary Python 3.10+, csx, latticed and cortex-config. No account, model download, browser plugin or elevation is required.

The app queries Cortex Configs, imports the invoice policy into Cortex Bible and records its reference ID. It seeds the offline Second Brain v2 cache with a synthetic failure pattern and requires real recall after an intentional check failure. Cortex Secret supplies a mock tax rate to an isolated child. A signed local workline changes the invoice from 100 to 107 cents. The review compares against main and checks that main remains unchanged. Closing the app discards its temporary home.

## Virtual Fork PR

The local view previews the proposal without a network write. To open a real review use a dedicated Nexus demo project with a pinned upstream and a personal fork policy. Seed a private demo upstream with the [baseline](invoice/invoice.py), [failing check](invoice/check.py) and [mock schema](invoice/cortex-secret.toml) at its root. In a disposable checkout of the demo invoice repository run the following with your own upstream and issue key. Stop if the policy would auto-land.

~~~sh
csx vc fork org/invoice-demo
csx vc sync
csx batch --verify-cmd 'python3 check.py' SUB invoice.py 'return cents' 'return cents + cents * rate // 100'
csx vc ship --issue DEMO-1 -m "Apply invoice tax" --verify-cmd "python3 check.py"
csx vc pr open --to org/invoice-demo --issue DEMO-1 --verify-cmd "python3 check.py"
~~~

Alternatively, from a fresh seed checkout use python3 /path/to/reference-app/virtual_fork.py org/invoice-demo DEMO-1 to preview the sequence. Add --submit only with approval for that dedicated upstream. The reviewer checks only invoice.py, the policy citation and the 107-cent test. Never use the production repository for the demo.
