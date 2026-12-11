use defmt::info;
use embassy_stm32::{adc::RingBufferedAdc, peripherals::ADC1};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};

pub static POTENTIOMETER_SIGNAL: Signal<CriticalSectionRawMutex, u8> = Signal::new();

const SAMPLES: usize = 16;
const MAX_TWELVE_BIT_RESOLUTION: f32 = 4095.0;

#[embassy_executor::task]
pub async fn potentiometer_task(mut adc: RingBufferedAdc<'static, ADC1>) {
    let mut measurements = [0u16; SAMPLES];

    loop {
        match adc.read(&mut measurements).await {
            Ok(_) => {
                let total: u32 = measurements.iter().map(|&x| x as u32).sum();
                let average = total as f32 / SAMPLES as f32;

                let percentage = ((average / MAX_TWELVE_BIT_RESOLUTION) * 100.0) as u8;

                info!("Potentiometer: {}%", percentage);
                POTENTIOMETER_SIGNAL.signal(percentage);
            }
            Err(_) => {
                info!("ADC reading error");
            }
        }
    }
}
