# 03 · System calls and IPC

[Handbook](README.md) · [Next · Objects, events and storage](objects.md)

Interprocess communication (IPC) moves requests between isolated services. A system call enters EL1 to exercise a kernel right. Most domain operations, such as reading a document revision, execute in an EL0 service reached through IPC.

## A round trip across the boundary

Suppose an editor asks the document service for metadata about D4. It holds a send handle to a service endpoint and a one-use reply endpoint. The request includes an object ID and a revision selector. The kernel does not interpret either field.

```text
Editor EL0              Kernel EL1                     Document service EL0
   │                          │                                │
   ├─ channel_send ──────────►│ validate, copy, enqueue        │
   │◄─ accepted ──────────────┤ assert READABLE ──────────────►│ port_wait returns
   │                          │◄───────────── channel_receive ─┤
   ├─ wait for reply ────────►│ copy bytes, install handles ──►│
   │      thread parked       │                                │ check grant, read D4
   │                          │◄─────────────── send response ─┤
   │◄─ wake, receive reply ───┤                                │
   │                          │                                │
```

Each message travels from the sending domain into kernel custody and then into the receiving domain. A signal makes a waiting thread eligible to run. It carries no document bytes. User-space code interprets the response after the kernel returns to EL0.

## Proposed call contract

An AArch64 user wrapper places the operation number and scalar arguments in an agreed register layout and enters the kernel through a supervisor call. Larger arguments use bounded user buffers. EL1 saves the caller context, selects the handler, validates handles and user ranges, performs the operation and returns a status plus any scalar results. The exact register assignments and binary layout require an ABI decision.

| Family | Illustrative operations | Required checks |
| --- | --- | --- |
| Handles | `inspect`, `close`, `duplicate_restricted` | Slot generation, type, right and subset rule |
| Channels | `create_pair`, `send`, `receive` | Direction, payload size, queue capacity, transfer rights |
| Waiting | `port_create`, `watch`, `unwatch`, `wait` | Observe right, signal mask, registration limit, deadline |
| Time | `timer_create`, `arm`, `cancel` | Clock, overflow, ownership and quotas |
| Memory | `region_create`, `map`, `unmap`, `seal` | Bounds, alignment, protection, aliases and available pages |
| Execution | `domain_create`, `thread_start`, `yield`, `exit` | Creation rights, valid entry and stack, resource group |
| Devices | `irq_bind`, `irq_ack`, `device_map` | Assigned device, interrupt owner, physical extent |

Expected errors include invalid handle, wrong type, denied, invalid range, insufficient capacity, would block, timed out, peer closed, cancelled and quota exceeded. Expose structured errors without leaking the identity of inaccessible resources.

### Copying rules

- Check integer overflow, buffer length, direction, accessibility and the total work bound. A user pointer is never a kernel reference.
- Copy control data into kernel-owned storage once before relying on its fields. A concurrent caller may change its own memory. Use fault-safe copy routines for both directions.
- Define fixed-width, versioned encodings at boundaries. Never expose Rust enum layout, raw references, vtables or uninitialized bytes. Reject malformed lengths and unsupported required fields before dispatch.
- Attribute the transport to an authenticated endpoint or kernel-established peer identity. A sender-supplied principal field is insufficient. Forwarded work also needs a verifiable delegation chain.

### Enqueue and transfer

A channel message contains a bounded byte payload and an ordered list of attached handles. The receiver refers to attachments by position. Numeric handle values are meaningful only inside their originating table.

For a move, validate the entire list and reserve queue space before committing. Success atomically moves the references into the queue and invalidates the sender's moved handles. Failure leaves them usable by the sender. Duplication requires explicit permission and may only reduce rights.

Receive reserves destination slots and validates output storage before consuming a message. Install fresh local handles and dequeue as one logical operation. If buffers are too small, return required sizes without consuming the message. A failed copy must leave no usable partial grant. Dropping undelivered messages releases their queued references.

Enforce a charge for queued memory and handles. Prevent unreachable reference cycles, initially by restricting queued endpoint transfers to safe patterns such as fresh reply endpoints. Decide the general cycle policy before permitting arbitrary channel graphs.

## Signals and ports

A signal is a condition on an object, such as readable, writable, expired, pending or peer closed. A port combines many waits. Each registration includes a caller-selected token, a signal mask and a generation. The returned token selects the handler without revealing an internal pointer.

1. Register and sample the object's condition atomically with respect to producers.
2. Coalesce duplicate readiness notifications for a registration. Preserve asserted state when a queue fills. Make overflow visible and support a rescan of watched conditions.
3. On wake, recheck the condition. Another thread may already have consumed the data. Drain up to a fairness bound, then yield or rearm.
4. On cancellation or close, invalidate the registration generation and wake affected waiters. A stale notification cannot refer to a new object in the reused slot.

For channel closure, deliver queued messages before end of stream. For saturated channels, a nonblocking send returns would block. Wait for writable, cancel or time out. Use explicit deadlines for dependency chains. No kernel lock may be held while waiting for user-space service work.

## Large transfers

For a rendered frame or source snapshot, the control message carries a region handle plus offset, length, format and revision. The receiving service validates the range and maps the permitted pages into its own address space. The kernel sets up page access. Bytes need not travel through the channel queue.

A producer writes an exclusively owned buffer, finishes writes, publishes it with the required synchronization and waits for a release before reusing it. A consumer validates metadata, acquires access, reads the buffer and signals completion. Use sealed snapshots for untrusted producers or security-sensitive review. Reclaim buffers after domain failure only once outstanding CPU and device access is quiescent.

## Cancellation and effects

A timeout ends a wait. It does not establish whether the remote operation ran. A request ID matches replies to outstanding requests. A separate durable operation ID distinguishes a retry of the same effect from a new effect. Cancel pending work when possible and reconcile uncertain outcomes through the [authority service](authority.md) before retrying.
