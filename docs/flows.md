# 10 · End-to-end data flows

[Handbook](README.md) · [Next · Delivery and validation](roadmap.md)

Follow one activity through four paths. The human owns Orchard workspace W7 and has adopted objective O12, “Keep Orchard builds passing.” The person has allowed isolated local builds, inspection of project diagnostics and a limited remote research budget with one provider. Updating source outside direct human edits requires review. Previous build evidence is available.

## 1. From a device interrupt to a document revision

The person types into the Orchard editor and saves a change to D4. The head advances from revision 41 to 42.

```text
Device       Kernel EL1             Driver EL0        Input EL0        Editor EL0
   │              │                      │                │                │
   ├─ interrupt ─►│                      │                │                │
   │              ├─ wake via port ─────►│                │                │
   │◄──── read device / drain buffer ────┤                │                │
   │              │◄─ acknowledge ───────┤                │                │
   │              │                      ├─ input report ►│                │
   │              │                      │                ├─ focused edit ►│
   │              │                      │                │                │
   │              │◄────────────────── channel_send to document service ───┤
   │              ├─ readable ─────► Document service EL0                  │
   │              │                      ├─ commit D4@42 ─► Store EL0      │
   │              │                      └─ revision receipt ─────────────►│
```

Arrows between isolated EL0 services abbreviate a [kernel-mediated channel transfer](ipc.md). Device reads use a specifically assigned mapping or approved device interface. The keyboard driver cannot use its interrupt handle to inspect a document.

| Step | Bytes or signal | Check and ownership transition |
| --- | --- | --- |
| Interrupt | Pending interrupt condition | EL1 identifies the bound source, records readiness and wakes the registered thread |
| Report | Device bytes in a driver buffer | Driver validates the report, drains pending work and acknowledges according to device rules |
| Focus | Interpreted input | Input service selects the focused surface, reserving trusted gestures |
| Edit | Widget-local text and cursor | Editor updates a private draft and draws immediate feedback |
| Save | Expected revision 41, edit bytes and a scoped write request | Document service checks the human's write right and current head |
| Commit | D4@42 and a pending publication | Store commits once, returns the new revision and makes the event eligible for delivery |

The editor can render before a save finishes. It marks the draft saved only on commit. A conflicting revision yields a comparison. Neither the raw key nor the draft has to reach an intelligence service.

## 2. From build failure to a derived objective

The person requests a build. A development service resolves an immutable input snapshot including D4@42, allocates a resource group and starts the toolchain with read access to the snapshot and write access to disposable artifacts. The test domain receives no general network or account access.

```text
Build B9 → diagnostic R9 → committed result → event E93
                                                │
                                       filtered delivery
                                                ▼
Prior failure + O12 ───────────────────────► attention
                                                │
                                                ▼
                                               O13 → investigation
```

The toolchain returns a nonzero outcome and diagnostic bytes over a bounded pipe or shared region. The build service validates the result, stores R9 and commits B9 with a pending event. The [event envelope](objects.md) names R9 without copying it into every subscriber queue.

The attention service is allowed to observe Orchard failures. It matches E93 with the earlier failure and O12, then checks for an existing investigation. The objective service creates O13 with the parent, question, evidence, spending ceiling and a stop condition. An agent reads R9 only through a separate read grant. If access is denied, it reports the gap without inventing the missing details.

**Recovery check.** If the broker restarts after delivery but before cursor persistence, E93 can recur. A unique investigation key scoped to the objective and evidence prevents duplicate work. If an event gap is too old to replay, refresh current build state and label missing history.

## 3. From a question to a frontier model and back

The investigation needs to compare the diagnostic with an approved source excerpt. The runtime prepares [request Q5](providers.md). A disclosure grant permits those fields to go to one project provider. It excludes the full repository, private notes and account tokens.

```text
Outbound
EL0   Investigation → context selection → policy and budget check
EL0   Provider adapter → secure transport → driver transmit buffer
I/O   Network device → approved provider

Inbound
I/O   Provider response → network device → assigned receive buffer
EL1   Receive interrupt → pending signal → wake driver
EL0   Driver → secure transport → bounded response stream
EL0   Adapter validation → evidence check → finding → proposal P6
```

The driver owns packet descriptors. The transport service assembles and validates the connection's byte stream. The provider adapter parses the protocol, checks length and schema, and associates the result with Q5. The intelligence runtime checks evidence against authorized revisions. EL1 handles mappings, waits and scheduling without interpreting prompts.

Suppose a model suggests a mismatch between two address types. The agent verifies the cited excerpt and prepares P6 in draft storage. If permitted, it tests the patch on a disposable snapshot. A passing experiment is evidence about that snapshot. It does not update D4 or complete O12.

**Failure check.** If the connection breaks mid-response, show the request as incomplete and reconcile cost. Do not execute a partial tool suggestion or send the data to an unapproved provider. If O12 is withdrawn during inference, prevent subsequent work on O13 and handle the late response under retention policy.

## 4. From human decision to visible result

The person opens a native diff of D4@42 and P6. The review shows the proposed operation, evidence, workspace and expected effects. A trusted gesture approves that exact version once.

1. The authority service records the decision and reserves it for X8. The execution service submits X8 and the scoped grant to the document owner.
2. The document service verifies the active grant and expected head at commit. Success atomically records D4@43, the receipt for X8 and a pending revision event. A stale head returns a conflict instead.
3. The editor receives the revision event, resolves the authorized snapshot and updates its view. The person can inspect X8 through the activity history.
4. The editor draws into its writable surface. It submits a frame generation and damage bounds through a channel. The compositor acquires the completed surface, validates bounds and composes the visible frame. The display service presents it and returns a release notification before buffer reuse.
5. Under the standing build delegation, a new build checks the committed revision. Record its actual result. Close O13 when the diagnosis satisfies its completion test. O12 can remain active as a continuing responsibility.

**Crash check.** If the editor loses its connection after commit, look up X8 and refresh D4. A restart must never create revision 44 by replaying the same approved edit. If X8 had instead triggered an external tool with an uncertain outcome, reconciliation would use its remote receipt or require review.

## What crosses each boundary

| Boundary | Permitted transfer in this example | Remains private |
| --- | --- | --- |
| EL1 to driver | Readiness, mapping rights, completion status | Other domains' memory and handles |
| Driver to editor via input service | Focused input | Unrelated sessions and trusted gestures |
| Document service to broker | Authorized revision metadata | Drafts and document bytes |
| Build service to intelligence | Failure metadata plus separately authorized evidence | Unrelated projects and raw input |
| Kluster to provider | Redacted diagnostic and approved excerpt | Whole repository, credentials and unrelated memory |
| Intelligence to executor | Proposal reference, decision and bounded operation | Authority over unrelated edits |
| Compositor to display | Completed frame and presentation metadata | Authority to change source documents |

These boundaries let Kluster explain a visible result using observed facts, a human purpose and an execution receipt. Each layer retains only the material it needs for its own role.
