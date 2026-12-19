# 04 · Objects, events and storage

[Handbook](README.md) · [Next · System services](services.md)

A document can appear in a project tree, a conversation, a build input set and a pending review. Kluster gives it one stable identity. Each view resolves the same object or pins a particular revision. Renaming or moving a view does not invalidate the others.

## Self-describing objects

A descriptor is a filtered description of what a caller can discover about an object. The owning service supplies a versioned schema, validates operations and maintains authoritative state. The registry resolves identities to permitted service endpoints. It must filter names, counts and relationships as well as content.

An example descriptor for a research agent might look like this.

```json
{
  "id": "D4",
  "kind": "source.document",
  "schema_version": 1,
  "revision": 42,
  "name": "allocator.rs",
  "properties": { "language": "rust" },
  "operations": [
    { "name": "read_revision", "input": "revision_selector.v1", "effect": "read" }
  ],
  "events": ["document.revised.v1"],
  "relationships": [
    { "type": "belongs_to", "target": "W7", "source": "workspace-service" }
  ]
}
```

The editor might additionally discover an operation to apply a revision-checked edit. An operation descriptor specifies input and output schemas, issuer, possible effects, required authority, error conditions and replay behavior. The caller must still present valid authority at invocation time. Descriptive text from a provider is untrusted input.

### Identity and lifetime

| Reference | Lifetime | Valid use |
| --- | --- | --- |
| Kernel handle | Until closed, transferred or domain teardown | Exercise granted rights in one handle table |
| Service endpoint | Live service instance | Send authorized requests, reconnect on failure |
| Persistent object ID | Across names, locations and restarts | Request authorized resolution |
| Revision reference | Until removed by retention policy | Reproduce a specific snapshot |
| Relationship | Until invalidated, expired or superseded | Traverse a permitted assertion with provenance |

Never reuse a deleted persistent identity for unrelated content. A tombstone records the minimum necessary fact of deletion while outstanding references are reconciled. Avoid revealing whether a hidden object ever existed.

## Persistence model

The store provides exact byte reads, structured metadata, revisioned writes, bounded transactions and durable operation lookup. A filesystem view maps names to IDs. Semantic collections can include an object in multiple views without duplicating its contents. Exporting to a conventional path creates a separate disclosure decision when data leaves the authorized workspace.

A proposed commit protocol for updating D4 follows.

1. Validate the service request and the expected revision under the owner's concurrency control. Stage new content in private storage.
2. Record the new revision, reference changes, operation result and pending publication in one recoverable transaction. Flush required content before making a durable commit visible.
3. On success, return the committed revision and operation ID. On revision conflict, retain the original and return enough information for an authorized re-review.
4. A publisher delivers the committed event and records progress. A restart may produce duplicates. Consumers deduplicate by producer and event ID.
5. On recovery, discard uncommitted staging, restore committed heads and resume pending publications. Checkpoint and compact only after readers and recovery requirements allow it.

If the store runs out of space or cannot persist required audit data, it must reject new consequential writes. Reserve recovery capacity. Use read-only recovery if integrity or ordering cannot be established. External provider effects need [separate reconciliation](authority.md) because a local transaction cannot commit a remote side effect.

## World model and indexes

The world model is a permission-filtered graph over durable facts, evidence and interpretations. Services contribute edges such as `contains`, `depends_on`, `produced_by`, `supports`, `derived_from` and `supersedes`. Store the assertion's issuer, source revision, evidence, visibility, validity interval and confidence where applicable.

```text
Human ──adopts──────► O12 ◄──supports──── O13
                       │                   │
                    concerns          investigates
                       ▼                   ▼
                      W7                  B9 ──motivates──► P6
                       │                   │                 │
                       │               built_from         targets
                       │                   ▼                 │
                       └──contains──────► D4@42 ◄────────────┘
```

An issuer can claim that B9 consumed D4@42. An inference about why it failed should be stored separately, linked to evidence and open to contradiction. A new revision invalidates assumptions about the head without rewriting the history of B9.

Index by identity, revision, name, time, relationship and full text. Semantic embeddings are optional derived indexes with model version, source revision and scope. Rebuild them after model changes. Apply access filtering during retrieval and again before disclosure. Recheck source revisions before acting on approximate results. A stale index must never determine whether a write is safe.

## Event contracts

A command requests a change, a query requests a view, a response reports an outcome and an event records an occurrence. The broker accepts a schema only from an authorized producer for that event family. Derive issuer identity from the authenticated service connection.

```json
{
  "event_id": "E93",
  "type": "build.failed.v1",
  "producer": "build-service",
  "sequence": 86,
  "subject": "B9",
  "workspace": "W7",
  "activity": "A17",
  "caused_by": ["E92"],
  "source_refs": ["D4@42"],
  "visibility": "project-members",
  "payload": { "diagnostics_ref": "R9" }
}
```

Record observation and commit times alongside sequence numbers. Use a monotonic clock for live deadlines, ordered producer sequences for resumption and causal references for relationships across streams. Wall time alone cannot establish causal order. Causal references may be redacted for subscribers without access to their sources.

| Kind | Delivery and history |
| --- | --- |
| Device readiness | Kernel signal, coalesced when safe, inspect underlying device state |
| Pointer motion or progress | Transient, latest useful value, no durable trail by default |
| Document revision or build result | Durable source record and replayable change notification |
| Approval, revocation or effect | Durable decision or operation ledger, independently queryable even if notification is lost |
| Cognitive finding | Scoped record linked to evidence, review and retention settings |

### Subscription and recovery

Request a filtered stream with an observe grant and an optional cursor. The broker constrains subjects and payload fields to that grant. A snapshot plus a matching stream watermark closes the gap between initial inspection and subscription. Resume strictly after the watermark. Check authorization again on delivery and replay.

Bound each subscriber queue. On a durable stream, leave lagging consumers a cursor to replay. If history has expired, signal a gap and require a fresh snapshot. Advance the durable cursor with the consumer's own committed update or use idempotent processing. Never block the input path on a slow intelligence subscriber.

## Retention and forgetting

Each workspace sets retention by record class. Deleting or restricting a source must invalidate inaccessible excerpts, summaries, embeddings and graph edges. Track derivation so cleanup can be verified. Filter immediately while physical cleanup proceeds. Backups need expiry and deletion markers that survive restoration. Show remaining retention obligations, external disclosures and incomplete cleanup to the user. A minimal operation receipt may outlive deleted content without retaining the content itself.
