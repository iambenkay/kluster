# 08 · Model and capability providers

[Handbook](README.md) · [Next · Human interaction](workspaces.md)

Kluster has two extension points. An intelligence provider computes a result from selected context. A capability provider exposes operations over resources. A model may recommend a tool call. Only Kluster's execution path can authorize and dispatch it.

## Intelligence runtime

Target frontier models such as Claude and GPT through provider adapters. A person's relationship with Kluster persists independently of provider accounts or chat histories. Keep the internal contract general enough to accept classifiers, symbolic planners, specialized prediction systems and future models. Local inference can be added through the same boundary later.

A request identifies the initiating principal, objective, task type, permitted input references, output schema, deadline, quality requirements, allowed destinations and budget reservation. Examples of task types include classification, summarization, code generation, reasoning, embedding, planning and evaluation. The runtime may fulfill a task with a deterministic method when appropriate.

### Routing and disclosure

1. Select providers capable of the requested operation and response format. Restrict the candidates by workspace policy, account, permitted data classes and user preference.
2. Construct a recipient-specific context. Remove secrets and unavailable references. If the task cannot be fulfilled within those limits, explain what is missing.
3. Estimate the maximum permitted request and response size. Reserve cost against the objective and the person's foreground or background allowance. Bound concurrent reservations. Refuse a request whose required spending cannot be contained under the selected policy.
4. Submit through the authenticated provider adapter. Stream progress through a bounded channel. Mark partial output as provisional. A partial response cannot trigger an effect.
5. Validate the completed response against the requested schema and source references. Record provider identity, model identifier, input manifest, timing, usage, status and uncertainties as policy allows. Reconcile reserved cost against actual usage.
6. Return a typed result to the requesting task. Reject obsolete results after cancellation, a relevant revision change or loss of authority. Require independent validation of factual claims before treating them as verified.

A provider timeout may have incurred a charge. Treat uncertain spending as reserved until reconciled. Retry only within the remaining budget. Failover to another provider is a new disclosure, so recheck destination permissions and rebuild context. If no eligible provider is available, preserve the task, offer direct interaction and indicate why reasoning is suspended.

### Example request

The following is an internal request description before materializing provider-specific input. The local IDs help Kluster account for work and need not be sent to the provider.

```json
{
  "request": "Q5",
  "objective": "O13",
  "task": "diagnose_build",
  "sources": ["R9:redacted", "D4@42:approved_excerpt"],
  "allowed_provider": "project_provider",
  "output_schema": "finding_with_evidence.v1",
  "limits": { "max_output_tokens": 1200, "deadline_ms": 30000 },
  "reservation": "C3"
}
```

A finding identifies a hypothesis, evidence references, known gaps and suggested checks. A valid schema proves shape only. Verify that cited evidence exists and is relevant. Use builds, tests or human review to establish whether the hypothesis is correct.

## Capability runtime

MCP is the primary interoperability mechanism for installing software capabilities. The registry also admits native service operations, browser actions and reusable procedures. Each adapter translates its external protocol into a common internal contract. Applications can evolve independently of the kernel's system call vocabulary.

```text
Human intent → plan → operation lookup → proposal
                                            │
                                decision or delegation
                                            ▼
Resource owner ◄── native / MCP / browser adapter ◄── executor
      │
      └── result, evidence and receipt → activity history
```

### Registration and installation

A package declares its publisher, version, protocol compatibility, supported resources, operations, requested accounts, network destinations, local access, widgets and update policy. Authenticate its origin, isolate any executable component and review privileges before enabling it. A local MCP server runs in a restricted domain. A remote server receives only requests and credentials approved for its destination.

The MCP client negotiates a supported protocol and discovers permitted tools, resources and prompts. Map those features to versioned descriptors. Tool descriptions and prompt templates are provider-supplied content. They cannot override system instructions, user goals or grants. Inspecting a resource may itself disclose a query or consume money.

| Registry field | Example |
| --- | --- |
| Stable operation and version | `development.build_snapshot.v1` |
| Input | Snapshot reference, target and test selection |
| Output | Build ID, status and diagnostic references |
| Effects | Read selected source, execute isolated build, write temporary artifacts |
| Required authority | Project read, approved execution environment, time and storage allocation |
| Disallowed by default | Network, personal credentials and mutation of source |
| Completion | Result queryable by operation ID |
| Failure | Timeout, missing toolchain, policy denial or invalid snapshot |

A provider's declaration is a claim. Constrain it through granted handles, credential scope, connection policy and isolation. For remote services where local enforcement is limited, label the trust assumption and treat unknown or ambiguous effects conservatively.

### Invocation and lifecycle

- Resolve the exact operation version, validate arguments and classify effects before review. Tie any approval to the provider identity, account, destination and normalized arguments.
- Dispatch with a scoped credential and deadline. Do not expose general account credentials to the model. Keep browser sessions, native grants and remote authorization distinct.
- Validate returned sizes, formats and references. Keep returned content untrusted. Publish attributed results, and use receipts to distinguish remote acceptance from verified completion.
- On incompatible schema or privilege changes, suspend affected invocations and request a new decision when the effect changes. Pin in-flight work to its reviewed version or invalidate it.
- On removal, withdraw discovery entries, cancel pending work where possible, revoke tokens and grants, and reconcile in-flight operations. Retain only permitted evidence of prior use.

## Composing a workflow

“Explain last quarter's spending” may combine a read grant for one account, local categorization, an approved summarization call and a native chart widget. The model can work from aggregated totals if transaction-level export is prohibited. The chart receives a scoped dataset. Adding a transfer operation would be a separate intent and decision. Installing the finance provider does not authorize every operation it advertises.
