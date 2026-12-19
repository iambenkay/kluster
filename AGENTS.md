# Kluster development

- Refresh your understanding of relevant code and the working tree before every task. Preserve the user's changes.
- Benjamin is the primary stakeholder and decision maker. Development is AI-assisted.
- Prefer small, expressive functions. Use comments for non-obvious invariants, hardware constraints and safety.
- Write and run automated tests alongside every code change. Cover core behavior and failure paths. Build or extend the harness when coverage is missing.
- Test hardware-independent logic on the host. Exercise boot code, CPU state, hardware interfaces and cross-boundary behavior in QEMU or on appropriate hardware. Compilation alone is insufficient.
- Run `cargo make test` for the core suite. Report what was tested and any hardware or paths left unverified.
- Preserve portability across CPUs and motherboards. Keep instruction sets, registers, exception handling and page-table formats in processor backends. Keep firmware protocols, device addresses and board discovery in motherboard backends. Use shared interfaces and hardware-independent data types in the kernel. Test shared behavior on the host and each affected backend in its boot environment.
