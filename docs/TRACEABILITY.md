# Traceability Matrix

## Format

Each implemented feature shall be linked from requirement to design, code, and verification evidence.

| Requirement ID | Design Element | Code Element | Verification Evidence | Status |
| --- | --- | --- | --- | --- |
| BRINGUP-RESET-001 | Startup sequence initializes `.data` and `.bss` before main | `src/main.rs::Reset` | Pending startup inspection test | In progress |
| BRINGUP-VTOR-001 | Vector table begins with stack pointer and reset vector | `src/main.rs::VECTOR_TABLE` | Pending symbol and memory map review | In progress |
| BRINGUP-GPIO-001 | Board LED can be driven from firmware | `src/main.rs::gpio_blink` | Pending board test | In progress |
| BRINGUP-WDT-001 | Watchdog policy is explicit during early bring-up | `src/main.rs::disable_watchdog` | Pending policy review and board test | In progress |

## Notes

- New requirements must be added before implementation work starts.
- Verification evidence links should point to repeatable commands, logs, or bench procedures.