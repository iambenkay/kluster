# Kluster implementation phases

[Design handbook](README.md) · [Engineering milestones and acceptance suite](roadmap.md)

Benjamin is the primary stakeholder and decision maker. Development is AI-assisted. Architectural changes that alter human authority, privacy, supported hardware or the software model should present the trade-offs and evidence for his decision. Implementation work should preserve the agreed guarantees and include reproducible checks.

The seven phases describe outcomes. The [roadmap](roadmap.md) breaks those outcomes into smaller engineering experiments. Advance on demonstrated behavior. Keep design proposals separate from release notes and implementation status.

## 1. Establish control of the machine

**Goal.** Boot from Raspberry Pi firmware and generic AArch64 UEFI into a diagnosable kernel that owns its memory and exception handling.

1. Establish early diagnostics, panic reporting and CPU identification. Capture the entry exception level on each platform.
2. Install fault vectors when Kluster owns exception handling. Exercise a controlled synchronous exception and inspect its syndrome and return address.
3. Normalize platform data into a validated boot description. Record usable physical ranges, reservations, device windows and display information. Complete the firmware handoff and establish the target privilege level.
4. Allocate physical pages, construct translation tables, apply memory attributes and enable a guarded kernel heap.

**Exit test.** Both paths can describe their memory, reject invalid extents, diagnose faults and allocate pages without touching reserved ranges. Diagnostics remain usable after relinquishing firmware services.

## 2. Establish the computational model

**Goal.** Give the [microkernel](kernel.md) a small, deterministic execution and communication model.

Implement live objects, generation-checked handles and restricted rights. Add interrupt routing, monotonic time, threads, context switching, bounded scheduling, signals, ports and [IPC channels](ipc.md). Exercise these mechanisms with kernel test threads before exposing them across domains.

**Exit test.** A timer wakes a blocked thread, a busy thread can be preempted and an idle CPU waits without polling. Race close against wait and prove a recycled handle cannot regain rights.

## 3. Establish user space

**Goal.** Place ordinary execution in isolated EL0 domains.

Introduce independent address spaces, executable loading, checked system calls, resource groups, protected handle transfer, shared mappings and service recovery. Use a minimal display owner and clock service for the first integrated demonstration.

**Kluster 0.1 target.** A clock service wakes on a timer and sends a value to a separate display service. Only the display service can map scanout memory. Stall the display, exercise backpressure and recover. Fault the clock domain and verify that the display survives. This release target depends on that narrow display path, with the full graphics system in Phase 4.

## 4. Establish the operating environment

**Goal.** Make resources accessible, durable and observable through [system services](services.md).

Deliver input, composition, native rendering, block storage, transactional [objects and events](objects.md), relationship queries, networking, secure transport and time. Bring up trusted human controls and the authority ledger before enabling consequential external work.

**Exit test.** Edit a document, restart during event publication, recover exactly one revision and reconcile a subscriber. Keep the interface responsive with a stalled background service.

## 5. Introduce intelligence

**Goal.** Enable one persistent intelligence and scoped specialists to pursue human objectives.

Implement [memory, context, attention, investigations and agents](intelligence.md). Support explicit objectives and derived supporting objectives only. Connect [frontier models and MCP providers](providers.md) through scoped adapters. Enforce [human authority](authority.md), disclosure policy and budgets independently of model output.

**Exit test.** Investigate a recurring failure, preserve the evidence across a restart and propose a revision-bound change. Deny execution after a grant is revoked. Switching providers must preserve the investigation and recheck disclosure.

## 6. Deliver the human computing experience

**Goal.** Compose work around intent, reusable widgets, direct manipulation and a first-class browser.

Deliver [persistent workspaces](workspaces.md), declarative UI composition, conversation, browser isolation, provider discovery and installation. Preserve pinned layouts, draft revisions, accessibility and trusted approvals across sessions.

**Exit test.** Complete the [Orchard walkthrough](flows.md) from input to verified result. Restore the workspace and inspect the decision trail without an active inference connection.

## 7. Reach daily-use reliability

**Goal.** Sustain interactive work across device failures, upgrades and competing workloads.

Expand multicore support, hardware acceleration and driver coverage. Improve power management, accessibility, developer tooling, secure updates, backup recovery and performance. Apply isolation and security checks throughout all phases.

**Exit test.** Publish target-specific latency, cost and reliability criteria. Reproduce recovery, rollback, privacy and load tests against those criteria before promoting a release.

## Parallel experiments

A hosted Rust track can exercise schemas, authorization, memory, provider adapters and UI prototypes while native work proceeds. Start browser feasibility experiments early. Use the same fixtures across both tracks and repeat isolation, device and timing tests on the native platform. Record the decisions that require hardware evidence in the [roadmap](roadmap.md).
