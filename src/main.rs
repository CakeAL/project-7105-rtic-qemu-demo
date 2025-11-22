#![no_main]
#![no_std]

use core::fmt::Write;
use panic_halt as _;
use rtic::app;
use rtic_monotonics::systick::prelude::*;

systick_monotonic!(Mono, 1000);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SignalState {
    RED,
    YELLOW,
    GREEN,
}

const NUM_BLOCKS: usize = 5;

#[app(device = stm32f3xx_hal::pac, peripherals = true, dispatchers = [SPI1, SPI2, EXTI0, EXTI1])]
mod app {
    use rtic_sync::{
        channel::{Receiver, Sender},
        make_channel,
    };

    use super::*;
    #[shared]
    struct Shared {
        uart: pl011_qemu::PL011<pl011_qemu::UART1>,
        track_blocks: [bool; NUM_BLOCKS],         // 运行区间
        signal_states: [SignalState; NUM_BLOCKS], // 每个区间后信号灯状态
    }

    #[local]
    struct Local {}
    const CAPACITY: usize = 5;

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        // init UART
        let uart = pl011_qemu::PL011::new(pl011_qemu::UART1::take().unwrap());

        Mono::start(cx.core.SYST, 8_000_000);

        let (s, r) = make_channel!(usize, CAPACITY);

        // 启动定时任务
        train_approach_task::spawn().unwrap();
        dispather_task::spawn(s).unwrap();
        update_signal_task::spawn().unwrap();
        train_move_task::spawn(r).unwrap();
        print_signal_states_task::spawn().unwrap();

        (
            Shared {
                uart,
                track_blocks: [false; NUM_BLOCKS],
                signal_states: [SignalState::RED; NUM_BLOCKS],
            },
            Local {},
        )
    }

    // 模拟列车接近
    #[task(shared = [track_blocks, uart], priority = 2)]
    async fn train_approach_task(mut cx: train_approach_task::Context) {
        let mut instant = Mono::now();
        loop {
            // 每4s模拟一个列车接近，进入第一个区间
            instant += 4000.millis();
            Mono::delay_until(instant).await;
            cx.shared.uart.lock(|uart| {
                writeln!(uart, "A train approaches the first block.").ok();
            });
            cx.shared.track_blocks.lock(|track_block| {
                if !track_block[0] {
                    track_block[0] = true;
                }
            })
        }
    }

    // 调度车辆前进
    #[task(shared = [track_blocks, signal_states], priority = 2)]
    async fn dispather_task(
        cx: dispather_task::Context,
        mut train_move_sender: Sender<'static, usize, CAPACITY>,
    ) {
        let mut track_blocks = cx.shared.track_blocks;
        let mut signal_states = cx.shared.signal_states;
        loop {
            // 模拟列车需要1s前进或等待一个区间
            Mono::delay(1000.millis()).await;
            (&mut track_blocks, &mut signal_states).lock(|track_block, signal_states| {
                for (curr_block, block) in track_block.iter().enumerate() {
                    // 当前区间有车*并且*信号灯不为红色，前进
                    if *block && signal_states[curr_block] != SignalState::RED {
                        train_move_sender.try_send(curr_block).ok();
                    }
                }
            });
        }
    }

    // 车辆收到前进信号，并前进
    #[task(shared = [track_blocks], priority = 4)]
    async fn train_move_task(
        mut cx: train_move_task::Context,
        mut train_move_receiver: Receiver<'static, usize, CAPACITY>,
    ) {
        while let Ok(curr_block) = train_move_receiver.recv().await {
            cx.shared.track_blocks.lock(|track_blocks| {
                track_blocks[curr_block] = false;
                // 如果下一个区间存在，该区间设置为有车
                if let Some(next_block) = track_blocks.get_mut(curr_block + 1) {
                    *next_block = true;
                }
            });
        }
    }

    // 更新信号灯
    #[task(shared = [track_blocks, signal_states], priority = 3)]
    async fn update_signal_task(cx: update_signal_task::Context) {
        let mut instant = Mono::now();
        let mut track_blocks = cx.shared.track_blocks;
        let mut signal_states = cx.shared.signal_states;
        loop {
            // 每隔 100ms 更新一次所有信号灯
            instant += 100.millis();
            Mono::delay_until(instant).await;
            (&mut track_blocks, &mut signal_states).lock(|track_blocks, signal_states| {
                for (i, state) in signal_states.iter_mut().enumerate() {
                    // 下一区间有车，信号灯红色，等待
                    // 下下区间有车，信号灯黄，前进
                    // 当前区间有车，不满足上述条件，信号灯绿色，前进
                    // 当前区间无车，信号灯红色
                    *state = match () {
                        _ if track_blocks.get(i + 1) == Some(&true) => SignalState::RED,
                        _ if track_blocks.get(i + 2) == Some(&true) => SignalState::YELLOW,
                        _ if track_blocks[i] => SignalState::GREEN,
                        _ => SignalState::RED,
                    };
                }
            })
        }
    }

    #[task(shared = [uart, track_blocks, signal_states], priority = 1)]
    async fn print_signal_states_task(cx: print_signal_states_task::Context) {
        let mut instant = Mono::now();
        let mut uart = cx.shared.uart;
        let mut track_blocks = cx.shared.track_blocks;
        let mut signal_states = cx.shared.signal_states;

        loop {
            instant += 500.millis();
            Mono::delay_until(instant).await;

            (&mut uart, &mut track_blocks, &mut signal_states).lock(
                |uart, track_blocks, signal_states| {
                    write!(uart, "[Signal] ").ok();

                    for (track, signal) in track_blocks.iter().zip(signal_states.iter()) {
                        // 区间是否有车
                        match track {
                            true => write!(uart, "🚄").ok(),
                            false => write!(uart, "  ").ok(),
                        };
                        // 信号灯显示
                        match signal {
                            SignalState::RED => write!(uart, "🔴 ").ok(),
                            SignalState::YELLOW => write!(uart, "🟡 ").ok(),
                            SignalState::GREEN => write!(uart, "🟢 ").ok(),
                        };
                    }
                    writeln!(uart).ok();
                },
            );
        }
    }
}
