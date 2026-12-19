# 09 · Human interaction

[Handbook](README.md) · [Next · End-to-end data flows](flows.md)

A workspace is a persistent view of an activity. It combines the person's objectives, selected resources, ongoing investigations, decisions, tools and layout. The human can move between conversation, direct manipulation and observing progress without losing the underlying task.

## A workspace for Orchard

```text
┌─ Orchard ───────────────────────────────────────────────┐
│ Goal   Keep builds passing           Research paused    │
├──────────────┬───────────────────────┬──────────────────┤
│ Resources    │ allocator.rs @42      │ Findings         │
│ Source       │                       │ Two failures     │
│ Decisions    │ Editable source view  │ 3 sources        │
│ Build B9     │                       │ Review proposal  │
├──────────────┴───────────────────────┴──────────────────┤
│ Build diagnostics           Show evidence   Open diff   │
├─────────────────────────────────────────────────────────┤
│ Ask Kluster…                         Activity   Pause   │
└─────────────────────────────────────────────────────────┘
```

The editor, diagnostics and findings views are separate widgets using authorized interfaces. A language request may add a memory diagram or replace the diagnostics view with a comparison. Pinned views, focus, cursor position, selection and unsaved edits must survive a suggested rearrangement. Offer undo for layout changes and a way to decline them.

## Workspace state

| Persist | Rebuild or reauthorize |
| --- | --- |
| Identity, title, owner, objectives and scoped references | Live service endpoints and resource handles |
| Pinned layout, accessibility preferences and view types | Render buffers, device mappings and focus routing |
| Draft revisions, decisions, checkpoints and pending reviews | Permissions, provider connections and current destination policy |
| History and subscriptions within retention policy | Authorized snapshots, cursors and missed-event reconciliation |

Opening a workspace authenticates the person, resolves visible objects and restores views against known revisions. Show missing or changed resources explicitly. A stale draft remains available for comparison. Switching workspaces removes the former context from active retrieval unless a deliberate cross-workspace grant exists.

Closing the presentation releases surfaces and input focus. Show which investigations may continue under existing delegations. Pausing work suppresses new background processing. Archiving a workspace suspends its objectives until explicitly resumed. Deleting it starts scoped cleanup and exposes unresolved external actions.

## Widget vocabulary

The intelligence proposes a declarative tree of native components. Useful primitives include text, lists, tables, forms, source editors, diffs, charts, canvases, timelines, trees, terminals, media controls and progress indicators. Each component declares its data bindings, permitted gestures and typed commands.

```json
{
  "workspace": "W7",
  "view": "split",
  "children": [
    { "view": "source", "resource": "D4@42", "pinned": true },
    { "view": "diff", "proposal": "P6", "base": "D4@42" }
  ]
}
```

The shell validates the tree against registered component schemas, resource limits and the person's rights. Data references resolve through scoped services. A field containing a resource ID supplies no authority. A model-generated string cannot introduce arbitrary executable code. Isolate custom components and limit terminal sessions to the granted environment.

Provide keyboard navigation, meaningful labels, focus order, text alternatives for charts, scalable typography and reduced motion. Voice and text share the same intent and decision model. Uncertain speech transcription requires clarification before consequential action.

## Browser as essential infrastructure

The browser has a direct human interface and a separately authorized agent interface. A human can browse the web normally, keep tabs and manage sessions. An agent can receive a selected observation, fill a draft form or request a navigation within a granted scope. Split reading, interacting, downloading, uploading, submitting and granting site permissions into separate operations.

Isolate page rendering from the trusted shell. Bind session access to a profile, tab, origin, allowed operations and lifetime. Reevaluate on navigation, redirect, account switch or origin change. Keep cookies, passwords and raw session tokens out of model context. A page requesting access to a local document has no authority to grant it.

Imported downloads enter a restricted staging area with source attribution. Inspect or open them through a permitted handler. Import to the knowledge store requires a separate policy decision. Browser history and page text do not become global memory by default.

A usable browser requires a rendering engine, fonts, input methods, networking, secure storage, media, graphics and isolation. Evaluate a port or compatibility layer as a dedicated engineering track. A remote browsing experiment must explicitly account for the additional disclosure boundary.

## Trusted controls

Approvals, credential prompts, permission changes, emergency pause and recovery use an OS-controlled display and input path. An ordinary widget can request review but cannot draw the trusted confirmation or accept it on the person's behalf. Prevent overlays during review and provide a trusted way to verify the requesting service.

The activity view answers four questions directly from records.

1. What is active and why?
2. What data has been consulted or disclosed, to whom and at what cost?
3. Which changes need a human decision and what would each change do?
4. Which work can be paused, revoked, corrected or undone?

When providers are unreachable, keep navigation, editing, inspection, decisions and recovery usable wherever their resources are available. Mark drafts, pending requests and stale findings clearly. Do not present cached suggestions as newly verified answers.
