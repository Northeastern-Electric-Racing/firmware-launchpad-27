
use crate::button::{BUTTON_SIGNAL, ButtonType};
use crate::potentiometer::POTENTIOMETER_SIGNAL;
use crate::temp::TEMPERATURE_SIGNAL;
use defmt::info;
use embassy_futures::select::{select3, Either3};
use embassy_sync::{
    blocking_mutex::raw::CriticalSectionRawMutex,
    signal::Signal,
};

#[derive(PartialEq, Eq, Clone, Copy)]
enum CarDirection {
    Forward,
    Reverse,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Gear {
    Gear1,
    Gear2,
    Gear3,
    Gear4,
}

pub static VELOCITY_SIGNAL: Signal<CriticalSectionRawMutex, i32> = Signal::new();

const MAX_TEMPERATURE: f32 = 35.0;

pub static FAULT_SIGNAL: Signal<CriticalSectionRawMutex, bool> = Signal::new();

pub struct Minicar {
    velocity: i32,
    gear: Gear,
    direction: CarDirection,
    faulted: bool,
}

impl Minicar {
    fn new() -> Self {
        Self {
            velocity: 0,
            gear: Gear::Gear1,
            direction: CarDirection::Forward,
            faulted: false,
        }
    }

    fn update_gear(&mut self, percentage: u8) {
        self.gear = if percentage < 25 {
            Gear::Gear1
        } else if percentage < 50 {
            Gear::Gear2
        } else if percentage < 75 {
            Gear::Gear3
        } else {
            Gear::Gear4
        };
    }

    fn accelerate(&mut self) {
        let increment = match self.gear {
            Gear::Gear1 => 5,
            Gear::Gear2 => 10,
            Gear::Gear3 => 20,
            Gear::Gear4 => 35,
        };

        let change = match self.direction {
            CarDirection::Forward => increment,
            CarDirection::Reverse => -increment,
        };

        self.velocity = (self.velocity + change).clamp(-100, 100);
    }

    fn brake(&mut self) {
        if self.velocity > 0 {
            self.velocity = (self.velocity - 20).max(0);
        } else if self.velocity < 0 {
            self.velocity = (self.velocity + 20).min(0);
        }
    }

    fn change_direction(&mut self) {
        self.direction = match self.direction {
            CarDirection::Forward => CarDirection::Reverse,
            CarDirection::Reverse => CarDirection::Forward,
        };

        self.velocity = -self.velocity;
    }

    fn set_fault(&mut self, faulted: bool) {
        self.faulted = faulted;

        if faulted {
            self.velocity = 0;
        }
    }
}

#[embassy_executor::task]
pub async fn state_machine_task() {
    let mut minicar = Minicar::new();

    loop {
        match select3(
            BUTTON_SIGNAL.wait(),
            POTENTIOMETER_SIGNAL.wait(),
            TEMPERATURE_SIGNAL.wait(),
        )
        .await
        {
            Either3::First(button) => {
                if !minicar.faulted {
                    match button {
                        ButtonType::Direction => minicar.change_direction(),
                        ButtonType::Accelerate => minicar.accelerate(),
                        ButtonType::Brake => minicar.brake(),
                    }
                }

                info!("Velocity: {} m/s", minicar.velocity);
            }

            Either3::Second(percentage) => {
                minicar.update_gear(percentage);
            }

            Either3::Third(temperature) => {
                let faulted = temperature > MAX_TEMPERATURE;

                minicar.set_fault(faulted);
                FAULT_SIGNAL.signal(faulted);

                if faulted {
                    info!("Temperature fault! Car stopped.");
                } else {
                    info!("Temperature normal. Fault cleared.");
                }
            }
        }

        VELOCITY_SIGNAL.signal(minicar.velocity);
    }
}
