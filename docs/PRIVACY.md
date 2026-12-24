# Security and privacy whitepaper

## Where data travels

Zero-exfiltration is a design goal for restricted workers. Inventory the trust boundary before enabling a provider. A local workspace contains source and local indexes. A signed pack contains source and must be access-controlled. Nexus stores project metadata, reviews and references. The zero-PG-blobs invariant excludes source blobs from PostgreSQL. It does not make issue text, filenames or user-authored notes private. Do not paste credentials into any of them. An external model sees the context supplied to it.

## Threat model

| Threat | Control | Residual risk and check |
|---|---|---|
| Replaced snapshot | The Trust Kernel verifies Ed25519 signatures against pinned keys. Release checksums bind each path to content. | A signature cannot make malicious code safe. Review the change and pin the signer independently. |
| Untrusted pull request | Restrict the worker to its projection and mock credentials. Exclude the parent environment, vault and broker. | Treat worker output as untrusted. Test isolation with synthetic canaries before allowing CI elevation. |
| Credential disclosure | The Blind Proxy replaces a scoped sentinel only on the permitted upstream route. Deny unmatched destinations. | The upstream still receives a credential. A conventional environment credential remains readable to its child process. Use separate test identities. |
| Replayed approval | Bind the causal token to the originating request and peer. Check age, signature, scope and single use. Revalidate on resume. | Reject stale or mismatched requests and revoke outstanding reviews after host changes. |
| Misleading host prompt | Cortex Permit requires exact signed arguments and foreground confirmation. No credential injection or password capture. | A policy must never trust a shell wildcard. Keep the broker off on shared hosts. |

## Incident drill

Pause approval, revoke active leases and isolate the affected worker. Two failed reviews latch the circuit breaker across restarts. Inspect sanitized audit events. Rotate any exposed credential at its issuer. Test denial and recovery on disposable data. Only the foreground owner may reset a stopped broker with `cortex-secret-brokerd --permit-reset`. Inspect status again before enabling a policy. A valid causal token alone cannot grant OS privileges.
