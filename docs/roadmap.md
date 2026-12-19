# 11 · Delivery and validation

[Handbook](README.md) · [Worked example](flows.md)

Build in verifiable increments. Each milestone has an observable outcome and a failure condition to exercise. The sequence expresses dependencies without assigning dates or claiming implementation status.

## Native system track

| Stage | Deliverable | Acceptance test |
| --- | --- | --- |
| 1. Platform handoff | Validated boot description, exception entry, early diagnostics | Exercise Pi and UEFI paths, reject malformed extents and diagnose an intentional exception |
| 2. Memory and user entry | Physical pages, virtual mappings, domain loader and EL0 entry | User code reads its own data, traps on protected memory and cannot leave data for a subsequent allocation |
| 3. Objects and rights | Typed handles, constrained transfer and object lifetime accounting | A stale handle fails after slot reuse, and restricted duplicates cannot regain rights |
| 4. Interrupts and scheduling | Timer, context switch, wait queues and idle path | A blocked thread wakes at its deadline, a CPU-bound thread is preempted and idle consumes no polling loop |
| 5. Protected communication | Channels, ports and sealed page sharing | Two isolated services exchange a payload and restricted handle, including queue-full and peer-death cases |
| 6. Interactive services | Driver, input, display, compositor and trusted recovery | A focused view responds to input while a stalled neighboring view is restarted |
| 7. Durable objects | Block storage, transactions, event broker, graph and indexes | Recover a committed revision after interrupted publication and rebuild its derived index |
| 8. External services | Network, time, credentials, remote provider and MCP adapters | Execute a scoped read, reject a forbidden destination and preserve control during disconnection |
| 9. Integrated experience | Browser, native widgets, persistent workspace and intelligence | Demonstrate the Orchard sequence through receipt, reboot and resumed inspection |

An early integration demonstration should use two EL0 services. A clock service waits on a timer, sends a counter value across a channel and sleeps. A display service renders the counter. Delay the display deliberately, bound the queue and recover without missing an unrelated deadline. The clock has no right to map the framebuffer.

## Intelligence and interaction track

Develop the contracts in a hosted Rust environment alongside the native work. Implement narrowly defined adapters for time, storage, IPC, UI and network access. Keep domain schemas, grant evaluation and objective logic independent of the host. A hosted simulation can establish behavior. It cannot prove AArch64 isolation or interrupt correctness.

1. Model objects, revisions and subscriptions with a deterministic clock. Reconstruct a workspace from a snapshot and event cursor.
2. Establish the authority ledger and mock capability providers before allowing external effects. Simulate a lost receipt and cancellation during review.
3. Implement explicit and derived objectives, bounded investigations, five memory stores or views and evidence-backed retrieval. Start with recorded fixtures and a deterministic inference adapter.
4. Test a real frontier adapter using permitted sample data and a capped account. Validate redaction, schema rejection, usage accounting and interruption.
5. Compose an editor, evidence view and trusted approval flow. Test accessibility and manual operation with inference disabled.
6. Port the same scenario to native services and compare the resulting records and decisions. Evaluate browser engine integration early because it may influence graphics, threading, memory and compatibility requirements.

## Cross-layer acceptance suite

| Property | Experiment | Required observation |
| --- | --- | --- |
| No lost wakeup | Deliver a signal while registering a wait and race cancellation with close | Work progresses or returns a defined cancellation, never indefinite sleep |
| Isolation | Offer mismatched handles, overflowing ranges and untrusted shared buffers | No unauthorized mapping, partial grant or cross-domain byte disclosure |
| Bounded work | Flood events and launch competing investigations | Input remains responsive, queues bounded, total child reservations within parent budget |
| Correct subscription | Interrupt a snapshot, replay duplicates and expire a cursor | Reconcile without a silent gap or duplicate consequential work |
| Causal explanation | Ask why X8 occurred | Trace from receipt through decision, evidence and O13 to O12 |
| Agency boundary | Submit a parentless goal or ask a model to authorize its own action | No autonomous goal or grant is created |
| Privacy | Put a private note in a related workspace and inspect the provider request | Neither the note nor an unauthorized derivative crosses the boundary |
| Revocation | Withdraw the parent during research and again just before commit | Block future dispatch, serialize the commit decision and report any prior effects |
| Review integrity | Change D4 after approving P6 | Reject the outdated edit and require review of the replacement |
| External uncertainty | Lose a provider response after acceptance | Preserve unknown outcome, avoid duplicate submission, reconcile cost |
| Recovery | Cut power at each step around commit and publication | Recover the old or new complete revision, never a mixed result |
| Continuity | Change provider and restart the system | Restore scoped knowledge and work, reacquire authority, preserve previous decisions |
| Human control | Disable inference and terminate a renderer | Trusted pause, inspection, direct editing and recovery remain reachable |
| Forgetting | Remove a source, rebuild indexes and restore a backup | No unauthorized excerpt, relationship or embedding reappears |

## Measurements and decision points

Measure input-to-display latency, scheduling delay, IPC round-trip time, idle wakeups, memory per domain, event lag, recovery time, retrieval quality, duplicate investigations, unnecessary interruptions and provider cost per completed objective. Report percentiles and workload descriptions separately for each hardware target. Establish numerical targets from representative interactive and background workloads.

| Open choice | Evidence needed before committing |
| --- | --- |
| AArch64 page sizes, address layout and allocator | Hardware support, boot footprint, mapping cost and fragmentation |
| Syscall numbering, encoding, channel limits and transfer restrictions | ABI tests, latency, quota behavior and object lifetime analysis |
| Scheduling policy and group weights | Tail latency, starvation and dependency inversion under concurrent work |
| Storage format, recovery protocol and retention defaults | Power-loss tests, restore behavior, storage wear and privacy review |
| Hardware trust boundary and device placement | Board-specific interrupt, DMA isolation, boot integrity and recovery properties |
| Browser engine and compatibility surface | Rendering correctness, resource use, patch maintenance and sandbox feasibility |
| Provider profiles, context limits and model selection | Approved data handling, response quality, actual costs and service failure behavior |
| User authentication, key custody and recovery | Threat model, hardware capabilities and recoverability after device loss |

Keep a design decision record for each resolved choice with the constraint, considered options, evidence, selected trade-off and conditions for revisiting it. Re-run the end-to-end scenario whenever a boundary changes.
