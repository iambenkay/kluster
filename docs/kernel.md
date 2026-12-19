# 02 · Boot and microkernel

[Handbook](README.md) · [Next · System calls and IPC](ipc.md)

The kernel's job is to make resource ownership, isolation, execution and communication predictable. A successful boot ends with a user-space system that can take input and recover from failure before contacting any intelligence provider.

## From firmware to the first user thread

Kluster targets bare-metal AArch64 on Raspberry Pi and generic AArch64 UEFI platforms. Platform entry code produces one validated boot description.

| Entry path | Responsibilities before common initialization |
| --- | --- |
| Raspberry Pi firmware | Establish a boot stack, initialize static memory, retain board information, reserve firmware and device regions, identify the boot CPU and park secondary cores. Obtain optional display information from the board interface. |
| UEFI | Select a compatible graphics mode, capture the final framebuffer description, load boot resources and collect the final firmware memory map. Complete the boot services handoff, refreshing the map and retrying on a stale map key. Retire firmware boot-service dependencies. |

The boot description carries physical extents and their types, kernel and boot image bounds, reserved ranges, CPU and device discovery data, interrupt controller and timer information, and optional framebuffer base, extent, stride and format. Copy or reserve any referenced data before reclaiming its backing pages. Reject overlapping usable and reserved extents unless the reserved range has been explicitly excluded.

1. Establish the supported exception level and processor configuration. Normalize supported entry states to EL1, install early exception vectors and provide a minimal diagnostic path. Reject unsupported entry states with an actionable diagnostic.
2. Reserve the kernel, boot stacks, exception stacks, page tables, firmware data, device windows, framebuffer and boot resources. Initialize physical allocation from verified free extents.
3. Install the kernel's translation tables, memory attributes and permission checks. Switch stacks and retire temporary mappings only after code, vectors and live data have stable addresses.
4. Initialize the kernel object allocator, handle tables, clocks, interrupt routing and scheduler. Enable interrupt sources only when a responsible handler exists.
5. Load the initial service manager from a trusted boot image. Map its executable and data separately, create its stack and install a minimal bootstrap handle table.
6. Enter EL0 at the initial thread's entry point. The manager starts services in dependency order and delegates specific endpoint, device and resource creation rights.
7. Establish input, output and recovery controls. Mount persistent state, authenticate the human, restore policy and reconcile incomplete operations. Resume eligible work only after these checks.

Firmware addresses and privileged creation handles must never appear in general discovery results. The bootstrap manager should delegate and drop rights that it no longer needs.

## Rust implementation boundaries

Use a freestanding Rust core for object ownership, allocation policy, wait registration and scheduling. Keep AArch64 exception entry, register access, page-table operations and context switching behind narrow architecture-specific interfaces. Board code supplies hardware discovery and resource descriptions. A driver must never have to infer board identity from a framebuffer address.

Give each unsafe boundary a concrete contract. A mapping constructor must document the validated extent, lifetime, cache attributes and aliasing rules. A device register wrapper must describe which hardware access it permits. Limit interrupt handlers to bounded operations with preallocated storage. Avoid holding a lock across a blocking operation or acquiring a lock from an interrupt that preempted its owner.

Use distinct Rust types for physical addresses, user virtual addresses, object IDs and handles. Represent exclusive resources with owning values and explicit transfer. A typed handle helps a caller select a valid operation, while the kernel independently validates the untrusted numeric value presented at the syscall boundary.

## Live kernel objects

| Kind | Kernel-owned state | Example transition |
| --- | --- | --- |
| Address space | Translation tables and mapping records | Region mapped or unmapped |
| Memory region | Backing pages, bounds and permitted attributes | Last mapping released |
| Thread | Saved registers, stack, run state and group | Waiting thread becomes runnable |
| Channel endpoint | Bounded queue, peer and transfer state | Empty queue becomes readable |
| Port | Wait registrations and pending notifications | Watched signal asserted |
| Timer | Monotonic deadline and optional interval | Deadline reached |
| Interrupt | Source, mask and acknowledgement state | Device attention pending |
| Device region | Approved physical window and access attributes | Driver mapping created |
| Resource group | CPU shares, memory ceilings and object quotas | Allocation refused |

A kernel object has a kind, live identity, lifetime accounting and type-specific state. Keep the common header small. Attach waiting support only to objects that need it. A shared Rust type or trait may express common behavior without exporting kernel layout to user space.

A domain's handle slot contains a reference, rights and a generation. Closing it invalidates that slot. Reuse must invalidate stale handles, including after counter exhaustion. References in queues, active mappings and outstanding waits participate in lifetime management. Closing a handle alone does not invalidate another domain's copy or erase bytes it has already read.

## Memory and isolation

A page allocator supplies zeroed pages to user domains. Virtual mappings combine the region's permissions, the caller's rights and the requested protection. Reject mappings that exceed any of the three. Keep kernel mappings inaccessible from EL0, enforce write versus execute separation, and guard stacks with inaccessible pages. Never expose uninitialized padding or remnants of another domain.

Large shared regions need an explicit owner, access phase and release protocol. A read-only recipient mapping alone cannot freeze a writer's aliases. For immutable input, seal writable aliases before sharing or copy into an immutable snapshot. Retire mappings and invalidate stale translations on all affected cores before recycling physical pages.

Device access requires a separate grant for the device window, interrupt and any direct memory access (DMA) buffers. Where hardware cannot confine device DMA, treat the reachable driver and device as trusted or disable that path. Ordinary CPU page permissions alone are insufficient for that guarantee.

## Exceptions and execution

On exception entry, save the interrupted context on a trusted stack and classify the cause. A user system call enters a bounded dispatcher. A recoverable mapping fault may resume after a permitted repair. An invalid user access terminates the offending domain and produces a restricted fault report. A kernel invariant failure enters recovery with minimal diagnostics, without depending on inference or a healthy graphical stack.

The scheduler chooses runnable threads. A wait parks a thread, an eligible signal wakes it, and a timer can preempt a long computation. Use bounded time slices and resource-group accounting so a busy service cannot monopolize a core. Synchronize signal checks with wait registration to prevent missed wakeups.

| Class | Examples | Scheduling objective |
| --- | --- | --- |
| Essential | Interrupt servicing, recovery, core IPC | Bounded service time and guaranteed progress |
| Interactive | Input, composition, direct edits | Low input-to-display latency |
| Foreground work | Requested build or inference response | Prompt progress within the user's budget |
| Background | Research, indexing, consolidation | Bounded share with suspension under pressure |

Avoid priority inversion on service dependencies through bounded priority donation or equivalent scheduling policy. Cap donation and prevent a client from buying unlimited CPU by issuing urgent requests. Begin with one boot CPU. Secondary CPUs require per-core exception stacks, synchronized object lifetimes, cross-core wakeups and translation invalidation before taking work.

When nothing is runnable, arm the next deadline and enter an interruptible idle state with a final synchronized work check. A dormant investigation consumes stored state and possibly a timer registration, never a dedicated spinning thread.

## Shutdown and restart

Stop admitting new effects, suspend background work, settle or mark outstanding operations, checkpoint durable state, flush storage and quiesce devices. A power loss can interrupt any step. Recovery therefore relies on persistent commit records and [operation reconciliation](authority.md), even after an apparently orderly shutdown. Reconstruct all live handles from fresh grants at boot.
