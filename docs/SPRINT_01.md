# Sprint 01

## Goal

Create a controlled bring-up baseline for the ATSAM4SD32C target.

## Stories

- Align the configured target MCU, ABI, and memory assumptions.
- Make the startup firmware warning-free under the project lint baseline.
- Create the initial project assurance artifacts.
- Preserve a working LED bring-up path on hardware.

## Definition Of Done

- Configuration files identify one MCU family and one target ABI.
- `cargo check` passes without warnings.
- The initial process documents exist and are reviewed.
- The bring-up path remains buildable.
- Open issues are recorded rather than left implicit.