# ESP32-C3 RTT Logging Demo (Rust)

This project is a minimal **bare-metal Rust application** for the **ESP32-C3** that demonstrates **Real-Time Transfer (RTT)** logging using `rtt-target` together with `esp-hal`.

The program runs in a `no_std`, `no_main` environment and periodically outputs messages and a counter over RTT, making it ideal for **low-overhead debugging** without using UART.

---

## ✨ Features

- ✅ Bare-metal Rust (`#![no_std]`, `#![no_main]`)
- ✅ ESP32-C3 support using `esp-hal`
- ✅ Real-Time Transfer (RTT) logging
- ✅ CPU clock configured to maximum frequency
- ✅ Simple timing using `Instant` and `Duration`
- ✅ Infinite loop with periodic debug output

---

## 🧠 What This Project Demonstrates

- How to initialize the ESP32-C3 using `esp-hal`
- How to configure CPU clock settings
- How to use **RTT** for fast, non-blocking debug output
- How to implement a minimal panic handler in a `no_std` environment
- How to implement a simple delay without an RTOS

---

## 🧩 Code Overview

### Key Attributes

```rust
#![no_std]
#![no_main]
