#![no_std]
#![no_main]

use esp_hal::{
    clock::CpuClock,
    main,
    time::{Duration, Instant},
    Config,
};
use esp_println::println;
use rtt_target::{rprintln, rtt_init_print};

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    esp_println::logger::init_logger_from_env();
    rtt_init_print!();
    
    let config = Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    println!("=== RTT TEST START ===");
    rprintln!("ESP32-C3 initialized successfully");
    rprintln!("Testing RTT output...");
    
    let mut counter = 0;
    
    loop {
        counter += 1;
        rprintln!("Counter: {}", counter);
        
        // Simple delay using Instant
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(1000) {}
    }
}