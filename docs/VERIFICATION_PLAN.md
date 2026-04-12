# Verification Plan

## Objectives

- Establish repeatable build verification.
- Review unsafe startup and MMIO code explicitly.
- Verify early hardware bring-up on the selected SAM4S board.

## Baseline Checks

1. `cargo check`
2. `cargo fmt --check`
3. `cargo clippy --bins -- -D warnings`
4. Symbol inspection of the vector table and reset handler placement
5. Hardware test: reset, LED blink, watchdog behavior, and UART smoke test

## Hardware UART Observation

- Terminal tool: `minicom` is recommended but optional.
- Alternatives: `picocom`, `screen`, or a scripted `pyserial` capture.

### Linux Setup

1. Install `minicom` if needed: `sudo apt install minicom`
2. Identify the USB CDC device: `ls /dev/ttyACM* /dev/ttyUSB*`
3. Open serial monitor at 115200 8N1: `minicom -b 115200 -D /dev/ttyACM0`

### Expected Behavior

- One boot line after reset: `boot: mck=120MHz uart0=115200 cd=65`
- Repeating line every about 2 seconds: `heartbeat-2s`
- LED period remains about 2 seconds per full on/off cycle

### Pass Criteria

- Serial output is readable at 115200 baud with no framing artifacts.
- Heartbeat interval is within expected tolerance on bench measurement.
- LED cadence and serial cadence are consistent with each other.

## Evidence Expectations

- Build command used
- Toolchain version used
- Result summary
- Reviewer name for safety-relevant code review
- Follow-up action for each failed item