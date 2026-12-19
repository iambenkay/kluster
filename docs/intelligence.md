# 06 · Intelligence and agency

[Handbook](README.md) · [Next · Authority and privacy](authority.md)

Kluster presents one persistent intelligence to its human. Specialist agents pursue scoped work on its behalf. The person can address a specialist directly, inspect its evidence and stop its work. The operating system owns continuity. A provider session can end without ending a relationship, a project or an investigation.

## Cognitive primitives

| Record | Essential fields | Purpose |
| --- | --- | --- |
| Human profile | Owner, declared preferences, observations, inferences, corrections, scopes | Personalize decisions and presentation while preserving the source of each preference |
| Intelligence identity | Owner, continuity ID, profile references, policy and memory roots | Restore the same relationship across providers and boots |
| Intent | Human input, workspace, interpretation, constraints, ambiguities | Preserve what was requested separately from how it was understood |
| Objective | Outcome, origin, parent, evidence, completion test, status, budget, review time | Define the purpose of work |
| Investigation | Question, motivation, unknowns, source policy, evidence, findings, stop conditions | Acquire useful knowledge without changing the subject of study |
| Plan | Objective, dependencies, candidate operations, effects, cost, checkpoints | Describe a route to an outcome |
| Task | Bounded step, agent, input revisions, deadline, result, cancellation token | Track a unit of execution |
| Agent | Identity, objectives, memory scope, grants, budget, pending requests, checkpoint | Maintain goal-directed work across execution intervals |
| Context | Task, authorized references, excerpts, provenance, recipient and expiry | Assemble just enough information for a computation |
| Proposal | Effect, targets, exact inputs, evidence, uncertainty, cost and review state | Separate possible action from permission to execute |
| Decision | Human or delegated issuer, scope, terms, expiry and outcome | Provide an inspectable basis for execution |

Relationships among these records form the cognitive part of the [world model](objects.md). The primary intelligence coordinates specialists and presents competing interpretations with their evidence. Coordination grants no automatic access to private specialist records.

## Two permitted origins of purpose

**Explicit objectives** arise from human intent. “Keep Orchard builds passing” becomes O12. Preserve the user's wording, identify the relevant workspace and agree on what “passing” means. Ask for clarification before actions whose scope or effects depend on an ambiguous interpretation.

**Derived objectives** address observed needs that support a human objective. Two failures involving allocator code motivate O13, “Determine why allocator builds repeatedly fail.” Link it to O12, the relevant build records and an explanation of how resolving it contributes to O12. A repeated failure is evidence of a question worth asking. It is insufficient evidence for a diagnosis.

Every derived objective must have a finite parent chain ending in a human objective. Reject cycles, missing roots and attempts to expand scope. A pattern with no suitable parent can be offered to the human as a suggestion. It cannot become an independent mission. The intelligence cannot originate goals to improve itself, alter its own runtime or pursue unrelated interests.

### Lifecycle and inheritance

```text
identified → evaluating → active → satisfied
                  │          ↕
                  │      waiting / suspended
                  └────► rejected

Any unfinished objective can become cancelled or obsolete.
```

Evaluate relevance, costs, dependencies and current grants before activation. Wait for evidence, an external result or a decision. Suspend work when a parent pauses, a budget expires or required access disappears. Mark completion only when evidence satisfies the stated test. Store the result and any remaining uncertainty.

A child is limited to the intersection of parent constraints, workspace policy, assigned grants and remaining budget. Reserve child spending from the parent. Withdrawal of O12 stops new work on O13, cancels eligible requests and invalidates pending execution rights. Previously committed effects remain visible. Reconcile in-flight results before marking cancellation complete.

## Continuous awareness

Continuous awareness means that relevant state can be recovered and observed across time. It does not require permanent model execution, screen capture or raw input collection.

1. **Observe.** Subscribe to approved changes and deadlines. Record a cursor and the source revisions. A missed stream interval triggers a new snapshot.
2. **Select.** The attention service groups related events, suppresses duplicates and evaluates relevance, urgency, novelty, reliability, possible harm, cost and the human's current focus.
3. **Recall.** Resolve the objective, related decisions, exact object versions and relevant prior episodes. Exclude inaccessible and obsolete context.
4. **Assess.** A rule, specialist algorithm or model may identify a gap, produce a tentative explanation, propose a plan or decide that nothing further is needed.
5. **Investigate.** Open a bounded question. Search approved sources, compare evidence and preserve contradictions. Stop on sufficient evidence, diminishing value, deadline, cancellation or budget exhaustion.
6. **Prepare.** Produce a finding, draft, simulation or proposal in scoped storage. Validate structured results and route requested effects to the authority service.
7. **Evaluate.** Compare the verified outcome to the objective. Record what happened and update relevant knowledge. Revisit only while useful and authorized.

Each step can yield. Store pending request IDs and input revisions before waiting. Ignore obsolete results for execution and retain only permitted evidence. Rate-limit feedback loops by tracking causal ancestry, duplicate questions, maximum work depth and cumulative budget.

### Attention and interruption

| Situation | Default treatment |
| --- | --- |
| A routine successful build | Update the workspace quietly |
| Several similar failures | Combine them into one investigation if relevant and funded |
| A proposed change awaiting judgment | Place it in the decision queue with evidence and a diff |
| A time-sensitive authorized warning | Interrupt according to the person's urgency settings |
| An unrelated private event | Exclude it from the objective and its model context |

Modes adjust priority. Interactive and collaborative work take precedence. Background research and memory consolidation yield to foreground activity. Quiescent mode retains only necessary wake sources. Private mode suspends selected observation and memory collection, with a clear indication of any minimum operational records.

A powered-off device performs no local work. On wake, reconstruct the latest authorized state and describe any gaps. Do not claim awareness of events for which no evidence is available.

## Five forms of memory

| Memory | Example | Lifetime and use |
| --- | --- | --- |
| Working | D4@42 excerpt and B9 diagnostic for one question | Bounded to a task and provider context, released on completion |
| Episodic | A build failed after a particular edit | Ordered experiences with source, time and retention |
| Semantic | The allocator API expects physical addresses | Revisable claims with supporting and contradicting evidence |
| Procedural | How to reproduce this project's build | Versioned steps validated against outcomes, each invocation separately authorized |
| Prospective | Recheck the hypothesis after the next build | Trigger and conditions tied to a live objective |

Consolidation selects relevant episodes and proposes structured claims, routines or reminders. A belief records its source class, evidence references, confidence, validity, last verification and superseding claim. Preserve human declarations, service observations, external assertions and model hypotheses as different sources. A correction can supersede an inference without silently rewriting the original observation.

Learning occurs through new evidence, revised knowledge, corrected preferences and validated procedures. A frequently accepted suggestion still needs authorization on its next use unless the human creates a standing delegation. Neither model retraining nor modification of Kluster's own code is necessary for this learning.

## Context construction

Start with an objective and a named recipient. Filter by principal, workspace, purpose, source visibility and allowed destination. Select exact inputs before approximate semantic matches. Rank candidates by relevance, freshness and evidence quality. Deduplicate, redact secrets and fit the remaining material within the context and cost budgets. Give each excerpt a stable source reference.

Keep trusted instructions, user intent and untrusted content separate. Evaluate disclosure against the final assembled request, including summaries and attachments. Record a permitted manifest of source revisions, redactions, destination and size. Never treat a provider's retained conversation as the authoritative memory store.

## Long-lived and temporary agents

A project specialist can persist for years. A research specialist can expire at the end of O13. Both are records managed by the runtime. Load an eligible checkpoint when a task becomes runnable, schedule bounded work on ordinary threads, then release working resources when waiting.

A resumed agent must resolve persistent references into fresh capabilities, verify its parent and budget, reconcile unfinished operations and refresh stale inputs. If two specialists disagree, retain both findings and show the uncertainty. Resolve factual differences through evidence or human judgment. Neither confidence nor majority vote expands authority.
