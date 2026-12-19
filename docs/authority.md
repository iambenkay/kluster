# 07 · Authority and privacy

[Handbook](README.md) · [Next · Model and capability providers](providers.md)

Kluster allows independent investigation within a human-defined boundary. A person can set that boundary once for recurring work, change it later and inspect its use. A goal describes a desired result. A grant separately describes what may be done to pursue it.

## Trust and failure assumptions

Assume provider responses can be wrong, documents can contain malicious instructions, tools can misdescribe effects, services can crash and a user can change their mind during execution. Treat browser content, imported files, model output and MCP metadata as untrusted data. Validate each request independently of the language used to propose it.

Protect the kernel, boot and recovery path, policy records, credential service and trusted input/display path. Keep model adapters, renderers and third-party tools outside those domains. Isolate executable extensions and apply limits to CPU, memory, storage, connections and provider use. A remote provider lies outside local enforcement once data reaches it.

## The authority chain

```text
Human decision or standing delegation
         ↓ scoped by identity, purpose, resource and time
Authority service → domain-specific grant and budget reservation
         ↓ service endpoint handle plus verifiable grant
Execution service → validated operation and exact inputs
         ↓ checked by resource owner at commit
Object revision or external operation receipt
```

The kernel checks the live handle and requested transport or memory rights. The owner of the target checks the domain operation. A channel to a banking provider does not authorize a transfer. An authorized service must preserve the initiating principal through intermediate calls to avoid using its broader authority on the caller's behalf.

| Permission | Example | What still needs separate authority |
| --- | --- | --- |
| Discover | See an available document interface | Observe or read the document |
| Observe | Learn a build failed | Read diagnostics or source |
| Read | Inspect a named revision | Send it to a remote model |
| Disclose | Send redacted diagnostics to one provider | Change providers or include additional files |
| Prepare | Write a candidate patch in a private draft area | Modify the source object |
| Execute | Apply a reviewed diff to D4@42 once | Apply it to a newer revision or publish externally |
| Delegate | Pass a subset to a specialist | Expand scope, duration or available budget |

## Standing delegations

A delegation records issuer, recipient, allowed operations, resource selectors, objective, workspace, destinations, conditions, cost limits, expiry, usage count, transfer restrictions and revocation generation. Prefer narrow, inspectable selectors. For example, a person could allow isolated tests against Orchard snapshots with no network access and a daily compute limit.

A child grant can only narrow its parent. Recheck every ancestor when issuing or exercising delegated rights. A revoked or expired ancestor invalidates dependent grants. Session lock, workspace removal and account changes prompt reevaluation. Permissions that must be revocable should use checked service endpoints or short renewable leases. An ordinary copied kernel handle cannot promise instantaneous recursive revocation.

The broker must check observe rights on both subscription and delivery. Invalidate active views, pending exports and cached retrieval results when scope shrinks. For mapped data, coordinate unmapping and revoke future access. Be explicit that disclosure cannot be undone for bytes already read.

## A decision with consequences

A trusted review surface presents the initiator, objective, evidence, exact action, scope, target version, account or recipient, outbound data, cost ceiling and reversibility. A person can reject, edit, approve once or deliberately grant a bounded future delegation. A generated widget cannot impersonate this surface or issue an approval.

For P6, bind the decision to an immutable edit, D4@42, W7, O13, the authorized operation and expiry. Any material change requires a new decision. Human edits to the proposal create a replacement version for review. Rejection ends that request. Avoid repeatedly asking for the same declined work.

### Operation X8

1. Resolve the authenticated principal and verify that O13 is active under O12. Validate policy, recipient, budget and the exact proposal reference.
2. Reserve the one-use decision and allocate a durable operation ID X8. Prevent concurrent attempts from consuming the decision twice.
3. At the resource owner, revalidate the grant generation, expiry and target revision under commit coordination. Serialize revocation with authorization of the effect. If revision 43 already exists, reject the stale proposal.
4. For a local write, commit the result and operation receipt together with the new revision and pending event. A repeated X8 lookup returns the existing result.
5. For a remote operation, persist intent before dispatch and send a provider idempotency key if supported. Confirm the outcome with a provider receipt or status query. Keep an ambiguous outcome unresolved when neither is available.
6. Release unused reservations, record actual cost and publish an appropriately filtered result. Distinguish rejected, cancelled, failed, committed and unknown.

A crash between remote acceptance and local receipt must never cause a blind retry. If the outcome cannot be established, show the uncertainty and require reconciliation. Undo may require a new compensating operation and fresh authority. Some external effects are irreversible.

## Privacy controls

- Give people per-workspace controls for observation, history, research sources, remote disclosure, allowed providers, interruption and retention.
- Keep credentials in a dedicated service. Use account-scoped requests and avoid including raw secrets in workspace context, event payloads, model requests or diagnostics.
- Treat a combination of innocuous facts as potentially sensitive. Check the complete outbound request. Preserve sensitivity when deriving summaries, embeddings and evidence links.
- Support inspection, correction, export and [forgetting](objects.md). Show which records remain for audit and which data has left the device.
- Keep a trusted pause and revoke action reachable without a model. Stop new dispatches, signal cancellation, prevent queued stale work and report any unsettled external operations.

## Audit and explanation

An audit entry ties operation ID, human or delegated issuer, grant version, agent, objective, requested effect, input revisions, destination, policy outcome, time, cost and result together. Protect the ledger from modification by ordinary services. Limit access to the ledger itself. Store references and concise evidence where possible instead of private content or unrestricted transcripts.

The question “Why did you do this?” should resolve to verified events, evidence, decision and outcome. The question “What did you do while I was away?” should separate observations, investigations, drafts, disclosures, costs, executed changes and unresolved operations. A generated explanation must agree with those records.
