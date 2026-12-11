
use crate::minicar::{FAULT_SIGNAL, VELOCITY_SIGNAL};
use embassy_futures::select::{select3, Either3};
use embassy_stm32::gpio::Output;
use embassy_time::{Duration, Timer};

#[embassy_executor::task]
pub async fn led_task(
    mut enable_led: Output<'static>,
    mut speedometer_led: Output<'static>,
) {
    let mut velocity = 0;
    let mut faulted = false;

    loop {
        if faulted || velocity == 0 {
            enable_led.set_low();
            speedometer_led.set_low();

            match select3(
                VELOCITY_SIGNAL.wait(),
                FAULT_SIGNAL.wait(),
                Timer::after(Duration::from_millis(1000)),
            )
            .await
            {
                Either3::First(new_velocity) => velocity = new_velocity,
                Either3::Second(new_fault) => faulted = new_fault,
                Either3::Third(()) => {}
            }
        } else {
            enable_led.set_high();

            let interval = match velocity.abs() {
                0..25 => 2500,
                25..50 => 2000,
                50..75 => 1000,
                _ => 500,
            };

            match select3(
                VELOCITY_SIGNAL.wait(),
                FAULT_SIGNAL.wait(),
                Timer::after(Duration::from_millis(interval)),
            )
            .await
            {
                Either3::First(new_velocity) => velocity = new_velocity,
                Either3::Second(new_fault) => faulted = new_fault,
                Either3::Third(()) => speedometer_led.toggle(),
            }
        }

        if faulted {
            enable_led.set_low();
            speedometer_led.set_low();
            velocity = 0;
        }
    }
}
