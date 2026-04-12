# Project Baseline

## Purpose

This project is the controlled firmware baseline for the ATSAM4SD32C device family on the SAM4S Xplained Pro hardware set.

## Baseline Configuration

- MCU baseline: ATSAM4SD32C device definition, package-specific board population to be recorded during board identification.
- Board baseline: SAM4S Xplained Pro, revision to be confirmed from physical hardware and matched to the design package in `bibliography/`.
- Toolchain baseline: `nightly-2026-04-08` with `clippy` and `rustfmt` installed.
- Rust target ABI: `thumbv7em-none-eabi`.
- Linker memory baseline: `memory.x` with 2048 KiB flash and 160 KiB RAM.
- Primary device reference: `bibliography/Atmel-11100-32-bitCortex-M4-Microcontroller-SAM4S_Datasheet.pdf`.

## Current Firmware Scope

- Reset and memory initialization.
- Minimal vector table containing Cortex-M core exceptions.
- Clock initialization prototype.
- Watchdog disable prototype.
- GPIO LED blink bring-up path.

## Open Baseline Items

- Record the exact board revision in use.
- Record the exact populated MCU package marking.
- Confirm the probe/debug configuration against the selected hardware.
- Expand the vector table to the full SAM4S peripheral set before interrupt-driven features are introduced.