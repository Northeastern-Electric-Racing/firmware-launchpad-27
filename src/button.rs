use embassy_futures::select::{Either3, select3};
use embassy_stm32::{exti::ExtiInput, mode::Async};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonType {
    Direction,
    Accelerate,
    Brake,
}

pub static BUTTON_SIGNAL: Signal<CriticalSectionRawMutex, ButtonType> = Signal::new();

#[embassy_executor::task]
pub async fn button_task(
    mut dir_button: ExtiInput<'static, Async>,
    mut accel_button: ExtiInput<'static, Async>,
    mut brake_button: ExtiInput<'static, Async>,
) {
    loop {
        match select3(
            dir_button.wait_for_falling_edge(),
            accel_button.wait_for_falling_edge(),
            brake_button.wait_for_falling_edge(),
        )
        .await
        {
            Either3::First(()) => BUTTON_SIGNAL.signal(ButtonType::Direction),
            Either3::Second(()) => BUTTON_SIGNAL.signal(ButtonType::Accelerate),
            Either3::Third(()) => BUTTON_SIGNAL.signal(ButtonType::Brake),
        }
    }
}
