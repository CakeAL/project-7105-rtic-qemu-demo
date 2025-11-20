#![no_main]
#![no_std]

use panic_rtt_target as _;
use rtic::app;
use rtt_target::{rprintln, rtt_init_print};
use systick_monotonic::{fugit::Duration, Systick};
use cortex_m_semihosting::hprintln;

#[app(device = stm32f3xx_hal::pac, peripherals = true, dispatchers = [SPI1])]
mod app {
    use super::*;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {}

    #[monotonic(binds = SysTick, default = true)]
    type MonoTimer = Systick<1000>; // 1kHz tick

    #[init]
    fn init(cx: init::Context) -> (Shared, Local, init::Monotonics) {
        rtt_init_print!();
        rprintln!("RTIC minimal example started");
        hprintln!("init");
        let mono = Systick::new(cx.core.SYST, 8_000_000); // 假设 8 MHz

        // 启动定时任务
        print_task::spawn_after(Duration::<u64, 1, 1000>::from_ticks(1000)).unwrap();

        (Shared {}, Local {}, init::Monotonics(mono))
    }

    #[task]
    fn print_task(_cx: print_task::Context) {
        rprintln!("Hello from RTIC every second!");
        hprintln!("Second");
        print_task::spawn_after(Duration::<u64, 1, 1000>::from_ticks(1000)).unwrap();
    }
}
