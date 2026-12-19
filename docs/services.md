# 05 · System services

[Handbook](README.md) · [Next · Intelligence and agency](intelligence.md)

Services own resources and provide versioned interfaces. Keep normal data paths short. A keystroke should reach the focused widget without passing through the event broker, persistent store or a model provider.

## Starting and locating services

The initial manager reads a trusted manifest listing each service's image, protocol versions, dependencies, resource group, requested handles, health deadline and recovery policy. It creates isolated domains, installs only approved bootstrap handles and waits for readiness before exposing an endpoint. A discovery result is scoped to the caller. It must never become a list of everything on the machine.

| Order | Service set | Ready when |
| --- | --- | --- |
| 1 | Manager, basic diagnostics, clock and device discovery | Failures can be reported without a graphical session |
| 2 | Input, display, block device and minimal recovery controls | The human can inspect boot status and select recovery |
| 3 | Store, identity, policy, operation ledger and registry | User data can be unlocked and pending effects reconciled |
| 4 | Event broker, object views, indexes and workspace shell | Authorized snapshots and subscriptions agree |
| 5 | Network, browser and capability providers | Connections are scoped and provider failures are isolated |
| 6 | Attention, memory, objectives, inference and agent execution | Eligible work has valid policy, budget, context and dependencies |

Independent services can start concurrently. Avoid bootstrap cycles by packaging a small recovery environment, initial policy and essential drivers with the trusted boot image. The full registry and persistent world model must never be prerequisites for starting storage.

## Device paths

### Input

The driver binds a specific interrupt and device window. The interrupt handler marks readiness and wakes the driver. The driver drains reports, acknowledges the hardware and completes the kernel acknowledgement protocol. The input service interprets keys or gestures, maintains focus and delivers input to the selected surface. It reserves a trusted path for recovery and decisions.

Input method composition, shortcuts and accessibility transformations happen within the granted session. Raw key reports and password contents stay out of semantic history. A widget can publish an authorized edit after it has meaning. See the [input trace](flows.md).

### Graphics

Give the display service exclusive access to scanout memory. Validate width, height, pixel format, stride and total extent before enabling output. A rendering library can offer direct drawing primitives for buffers the caller owns. A widget renders into bounded surfaces and submits damage rectangles with a generation and completion fence.

The compositor checks ownership, dimensions, clipping and stacking rules. It combines ready surfaces and reserves a protected display area for trusted controls. Use separate buffers for drawing and presentation, with explicit release before reuse. Drop superseded frames under load while preserving the last valid presentation. A stalled widget must never stall trusted input.

### Storage

A block driver handles device requests, completion interrupts, flushes and errors. A volume service handles allocation and recovery metadata. The object store above it defines transaction, revision and reference semantics. Keep names, indexes and knowledge interpretation above the block boundary. Pin pages for device transfers until completion or verified cancellation.

The storage interface must expose actual persistence guarantees. Where durable barriers cannot be established, surface a degraded mode and withhold work that depends on a durable authorization or result. Verify backups by restoring into an isolated volume and checking revisions, deletion markers and pending-operation state before activation.

### Network and time

A network driver owns packet buffers and device queues. The network stack manages transport and name resolution. A connection broker constrains destinations, callers and session lifetimes. Use vetted secure transport and identity libraries for remote providers. Use trusted time for expiry and certificate checks, with monotonic deadlines for local waits.

Authorize redirects and new destinations separately. The credential service binds secrets to an approved provider and account. Keep credentials out of prompts, logs and generic tool arguments. Expose bounded streams with backpressure, cancellation and explicit connection loss. Retry only when operation semantics permit.

## Resource and power policy

Charge memory, CPU, queue bytes, open handles and device work to the responsible group. Apply soft pressure by pausing indexing, releasing caches and checkpointing background work. Reserve capacity for human control, input, essential storage and recovery. A hard limit denies additional allocations with an explicit error.

Before suspend, stop device submissions, flush durable writes, quiesce DMA and checkpoint eligible work. On resume, reset invalid device state, re-establish clocks and network sessions, check policy expiry and resynchronize streams. A missed timer prompts reevaluation of relevance. It does not authorize execution of missed actions.

## Failure and upgrade contracts

The manager watches service endpoints and thread termination. On failure, close stale endpoints, revoke outstanding access as appropriate, reconcile in-flight work and restart into a fresh domain. Use bounded retries and backoff. Repeated failure isolates the component and exposes a recovery choice.

| Failure | Surviving behavior |
| --- | --- |
| Renderer crash | Preserve workspace layout and other surfaces, recreate only the failed view |
| Broker restart | Serve authoritative objects directly and replay from retained cursors |
| Search corruption | Fall back to exact reads, rebuild the derived index |
| Policy unavailable | Deny new protected work, retain trusted stop and recovery controls |
| Provider outage | Preserve investigations and drafts, show pending requests and costs |
| Uncertain device state | Quiesce or reset before reassigning memory or device ownership |

For upgrades, verify package identity and integrity, compare requested rights, negotiate protocol versions and stage reversible state migrations. Require a new human decision for broader authority. Keep a recoverable image and test rollback against the persisted schema. Never silently restore expired grants or replay external effects after rollback.
