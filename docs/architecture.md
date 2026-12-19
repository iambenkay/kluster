# 01 · Architecture

[Handbook](README.md) · [Next · Boot and microkernel](kernel.md)

Kluster separates the mechanisms that make computation safe from the services that give it meaning. The kernel can tell that a channel is readable. A development service can tell that a build failed. An intelligence service can relate that failure to a person's objective. Each interpretation has its own source and its own access rules.

## Execution and trust boundaries

```text
Human
  │ language, gestures, edits, decisions
  ▼
EL0  Workspaces, widgets, browser       Trusted decision and recovery UI
       │                                    │
       ▼                                    ▼
EL0  Intelligence services             Identity and authority services
     attention, memory, objectives      policy, grants, audit, budgets
     agents, planning, evaluation           │
       │                                    │
       └────── scoped service requests ─────┘
                       │
EL0  Object store, event broker, indexes, capability registry
     model adapters, MCP clients, execution service, network stack
     display, input, storage and other isolated drivers
                       │
              system calls / returns
═══════════════════════╪══════════════════════════════════════════
EL1  Microkernel       │
     objects, handles, address spaces, threads, scheduling,
     channels, signals, ports, interrupts, clocks and mappings
                       │
Hardware               CPU, RAM, interrupt controller and devices
```

EL0 and EL1 denote the target AArch64 user and kernel exception levels. Each EL0 row contains multiple protection domains. Lines show dependencies, never implicit permission. In particular, a browser renderer, model adapter and trusted approval surface must not share a protection domain. EL0 services communicate through kernel-mediated endpoints or explicit shared mappings.

A small trusted base protects each guarantee. The kernel protects memory and handle rights. The authority service and the service owning a resource enforce user policy. The trusted input and display path protects decisions. A compromised service holding broad device access could undermine those guarantees, so device isolation is part of the trust design.

## Primitives and ownership

| Primitive | Meaning | Authority over its state |
| --- | --- | --- |
| Kernel object | Live computational resource | Kernel |
| Handle | Local reference with rights to a live object | Kernel handle table |
| Persistent object | Resource with stable identity, schema and revisions | Owning service using the object store |
| Relationship | Typed assertion connecting identities | Named source with evidence and visibility rules |
| Capability | Permission to use an operation within a scope | Kernel for handles, resource service for domain operations |
| Event | Attributed record of a change or observation | Authorized producer |
| Intent | Human expression of a desired outcome | Human, with interpretation recorded separately |
| Objective | Persistent outcome with bounds and completion conditions | Objective service |
| Context | Authorized selection of information for one activity | Context service |
| Agent | Persistent identity and state for goal-directed work | Intelligence runtime |
| Workspace | Human view of work, decisions, tools and layout | Workspace service |

A service is a program exposing a defined interface. A protection domain contains an address space, a handle table and the threads allowed to use them. A thread is a schedulable stream of instructions. A service may use several threads. Many dormant agents may be represented by records with no executing thread. These three lifetimes are independent.

## Design rules

1. **Give mutable state an owner.** The owner validates a request, serializes conflicting updates, commits the new state and publishes the result. Other services submit requests or read permitted snapshots.
2. **Use the narrowest communication mechanism.** Use Rust calls inside a trust boundary, channels for protected requests, mapped regions for bulk bytes and events for interested observers. Ordinary computation does not require message dispatch.
3. **Separate access from discovery.** Inspecting a descriptor, observing a change, reading content, editing content and sending content to a provider require distinct rights.
4. **Preserve attribution.** A service observation, a human declaration and a model inference have distinct provenance. A derived claim cannot silently replace the source.
5. **Keep time and money bounded.** Charge physical work to a resource group and inference to an objective budget. Child activity consumes the parent's allocation.
6. **Separate proposal from effect.** The execution service can submit an approved operation. The owner of the target must check the operation again at the point of effect.

## Three paths through the system

| Path | Example | Completion condition |
| --- | --- | --- |
| Control | Request a build of an immutable snapshot | Service accepts or rejects a request ID |
| Data | Build service reads source through a read-only mapping | Mapped extent is released or revoked safely |
| Observation | Build service records a failure | Authorized consumers can reconcile with the stored result |

A successful send establishes transport acceptance only. Callers distinguish acceptance, execution, commit and publication. A subscriber can process an event much later without delaying the originating interaction.

## Where intelligence belongs

The cognitive layer is a group of protected user-space services. Kluster gives it native access to authorized objects, relationships and events through the same interfaces other services use. A model invocation is an external computation over a deliberately selected context. It receives neither a kernel handle table nor the user's whole world model.

Intelligence may suggest a policy change or identify a bottleneck in human work. Scheduling invariants, memory safety and admission decisions remain enforceable without inference. Direct controls must remain available to stop work, revoke access, inspect state and recover from faults.

## Compatibility boundary

The software ecosystem centers on capability providers and reusable views. Conventional desktop applications and a POSIX ABI are outside the core contract. A compatibility service may present paths, streams or process-like interfaces where a browser or development tool requires them. Such views must preserve underlying object identity and rights. A compatibility component has no ambient entitlement to the user's projects.
