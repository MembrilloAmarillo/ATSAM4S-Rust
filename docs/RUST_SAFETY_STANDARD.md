# Rust Safety Standard

## Intent

These rules are the project-specific Rust equivalent of a MISRA-style coding baseline for embedded firmware.

## Mandatory Rules

- No dynamic allocation in runtime code.
- No `std`; the firmware remains `no_std`.
- All `unsafe` blocks require a short justification tied to a hardware or language invariant.
- `unsafe` use is limited to startup, linker symbols, vector table setup, MMIO access, and interrupt entry points.
- Warnings are treated as errors.
- Panicking behavior must be explicit and documented.
- All register addresses and bit meanings must be traceable to the datasheet or vendor device definitions.
- Integer conversions and arithmetic assumptions must be explicit.
- Public interfaces for hardware services must expose safe behavior wherever practical.

## Review Rules

- Every merge request must review new `unsafe` blocks separately from functional logic.
- MMIO accesses must be checked against the selected device variant.
- Interrupt handlers must be checked against the fixed vector position for the targeted MCU.
- Any deviation from these rules must be recorded before merge.