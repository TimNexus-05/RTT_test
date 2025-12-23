# RTT Test for ESP32-C3

This project demonstrates Real-Time Transfer (RTT) logging on an ESP32-C3 microcontroller using Rust and the ESP-HAL.

## Prerequisites

- [Rust](https://rustup.rs/) installed
- ESP32-C3 target: `rustup target add riscv32imc-unknown-none-elf`
- [probe-rs](https://probe.rs/) for flashing and debugging (optional, for hardware)
- [VS Code](https://code.visualstudio.com/) with recommended extensions

## Building

```bash
cargo build
```

## Running in Wokwi

1. Open the project in VS Code.
2. Install the Wokwi extension if prompted.
3. Open `diagram.json` in Wokwi to simulate.

## Flashing to Hardware

Use probe-rs to flash:

```bash
cargo run
```

Or manually:

```bash
probe-rs run --chip=esp32c3 target/riscv32imc-unknown-none-elf/debug/RTT_test
```

## Logging

The project uses RTT for logging. In Wokwi, logs appear in the terminal. On hardware, use probe-rs to view RTT output.

## Project Structure

- `src/bin/main.rs`: Main application
- `src/lib.rs`: Library (empty)
- `wokwi.toml`: Wokwi configuration
- `.cargo/config.toml`: Build configuration
- `.vscode/`: Editor settings and tasks