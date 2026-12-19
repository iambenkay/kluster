# Kluster operating system

Kluster is a proposed AI-native operating system for AArch64. A person works with a persistent intelligence that remembers decisions, investigates questions and coordinates specialist agents. The person supplies the purpose and controls what the system may do on their behalf.

Imagine asking Kluster to investigate why a project keeps failing to build. It can assemble the relevant revisions, recall an earlier decision, consult an approved model and prepare a change. You can inspect the evidence and edit the proposed change yourself. Applying it requires your decision or a delegation you have already granted. If you leave halfway through, the investigation, evidence and pending decision survive the session.

That experience determines the operating system design. Objects give work a stable identity. Capabilities constrain access. Events let the system notice change. A workspace brings the relevant pieces together for the human.

[Implementation phases](phases.md) · Seven delivery goals, the Kluster 0.1 demonstration and the role of hosted experiments.

## How to read this handbook

Everything here describes the **target design**. “Must” marks a property an implementation has to preserve. Interface names, field layouts, limits and examples are proposals. They can change without changing the underlying guarantees. The [delivery plan](roadmap.md) identifies decisions that still need experiments.

| Chapter | Design question |
| --- | --- |
| [01 · Architecture](architecture.md) | What runs where, what does each layer own and how do the primitives fit together? |
| [02 · Boot and microkernel](kernel.md) | How does Kluster take ownership of the machine, isolate execution and schedule work? |
| [03 · System calls and IPC](ipc.md) | What crosses the privilege boundary, how do direct transfers work and what wakes a thread? |
| [04 · Objects, events and storage](objects.md) | How does state acquire durable identity, meaning, history and relationships? |
| [05 · System services](services.md) | Who owns devices, storage, networking, graphics and service recovery? |
| [06 · Intelligence and agency](intelligence.md) | How does Kluster remember, learn, direct attention and pursue human objectives? |
| [07 · Authority and privacy](authority.md) | Who can observe, disclose, decide and act? How can a human stop or audit work? |
| [08 · Model and capability providers](providers.md) | How do frontier models, MCP servers and native capabilities participate? |
| [09 · Human interaction](workspaces.md) | How do workspaces, widgets, the browser and trusted controls behave? |
| [10 · End-to-end data flows](flows.md) | How does a keystroke become a revision, a finding, a decision and a visible result? |
| [11 · Delivery and validation](roadmap.md) | In what order should these properties be built and how will we know they hold? |

For a concrete first read, start with the [end-to-end example](flows.md). For kernel design, read chapters 1–5 together. For agent behavior, read chapters 6–9 alongside the object and event contracts in chapter 4.

## Commitments

- **Human purpose.** Accept explicit objectives and derive supporting objectives with evidence. Independent goals for the intelligence's own improvement are outside the design.
- **Continuity.** Identity, memory, decisions and work belong to the user across model switches, service restarts and reboots.
- **Bounded autonomy.** Observation, research and preparation operate within granted scopes and budgets. A model's output cannot create authority.
- **Composed software.** People obtain capabilities primarily through the Model Context Protocol (MCP). They interact through language, direct manipulation, reusable widgets and a first-class browser.
- **Core services remain available.** Scheduling, isolation, permissions, device control and recovery remain deterministic when inference is unavailable. Frontier services are the primary inference path. Offline inference is outside the initial scope.
- **Inspectable behavior.** A person can follow a proposed action back to its objective, source information, applicable grant and resulting state change.

## Example identifiers

The chapters use one hypothetical project, Orchard, to illustrate the contracts. Identifiers are labels for reading the examples. Possession of a label never grants access.

| ID | Meaning |
| --- | --- |
| `W7` | Orchard development workspace |
| `O12` | Human objective to keep Orchard builds passing |
| `O13` | Supporting objective to investigate repeated allocator build failures |
| `D4@42` | Source document D4 at revision 42 |
| `B9` | Build of the snapshot containing that revision |
| `R9` and `E93` | Stored diagnostic and failure event for B9 |
| `Q5` and `C3` | Model request and its spending reservation |
| `P6` | Proposed edit based on revision 42 |
| `X8` | One authorized attempt to apply the reviewed edit |
