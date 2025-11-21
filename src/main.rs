#![no_main]
#![no_std]

use core::fmt::Write;
use panic_halt as _;
use rtic::app;
use rtic_monotonics::systick::prelude::*;

systick_monotonic!(Mono, 1000);

#[app(device = stm32f3xx_hal::pac, peripherals = true, dispatchers = [SPI1])]
mod app {
    use super::*;

    #[shared]
    struct Shared {
        uart: pl011_qemu::PL011<pl011_qemu::UART1>,
    }

    #[local]
    struct Local {}

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        // init UART
        let mut uart = pl011_qemu::PL011::new(pl011_qemu::UART1::take().unwrap());

        Mono::start(cx.core.SYST, 8_000_000);
        // 启动定时任务
        writeln!(uart, "Hello, world!").unwrap();
        print_task::spawn().unwrap();
        (Shared { uart }, Local {})
    }

    #[task(shared = [uart])]
    async fn print_task(mut _cx: print_task::Context) {
        loop {
            _cx.shared.uart.lock(|uart| {
                writeln!(uart, "Tick 😋").unwrap();
            });
            Mono::delay(1000.millis()).await;
        }
    }
}
