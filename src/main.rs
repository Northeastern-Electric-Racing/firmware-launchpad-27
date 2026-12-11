
#![no_std]
#![no_main]

mod button;
mod led;
mod minicar;
mod potentiometer;
mod temp;

use cortex_m::peripheral::SCB;
use cortex_m_rt::{ExceptionFrame, exception};
use defmt::info;
use embassy_executor::Spawner;
use embassy_stm32::adc::{Adc, AdcChannel, CONTINUOUS, Exten, SampleTime};
use embassy_stm32::exti::ExtiInput;
use embassy_stm32::exti::InterruptHandler;
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::i2c::{self, I2c};
use embassy_stm32::time::Hertz;
use embassy_stm32::{
    Config, bind_interrupts, dma, interrupt,
    peripherals::{self},
};
use static_cell::StaticCell;
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct ExtiIrqs {
    EXTI9_5 => InterruptHandler<interrupt::typelevel::EXTI9_5>;
    EXTI15_10 => InterruptHandler<interrupt::typelevel::EXTI15_10>;
});

bind_interrupts!(struct I2cIrqs {
    DMA1_STREAM2 => dma::InterruptHandler<peripherals::DMA1_CH2>;
    DMA1_STREAM7 => dma::InterruptHandler<peripherals::DMA1_CH7>;
    I2C2_EV => embassy_stm32::i2c::EventInterruptHandler<peripherals::I2C2>;
    I2C2_ER => embassy_stm32::i2c::ErrorInterruptHandler<peripherals::I2C2>;
});

bind_interrupts!(struct AdcIrqs {
    DMA2_STREAM0 => dma::InterruptHandler<peripherals::DMA2_CH0>;
});

static ADC_DMA_BUF: StaticCell<[u16; 32]> = StaticCell::new();

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Config::default());

    info!("Welcome to Firmware Launchpad!");

    let adc_dma_buf = ADC_DMA_BUF.init([0u16; 32]);

    let adc = Adc::new(p.ADC1).into_ring_buffered(
        p.DMA2_CH0,
        adc_dma_buf,
        AdcIrqs,
        [(p.PA3.degrade_adc(), SampleTime::CYCLES144)].into_iter(),
        CONTINUOUS,
        Exten::DISABLED,
    );

    let mut i2c_config = i2c::Config::default();
    i2c_config.frequency = Hertz::khz(100);

    let i2c = I2c::new(
    p.I2C2,
    p.PB10,
    p.PB11,
    p.DMA1_CH7,
    p.DMA1_CH2,
    I2cIrqs,
    i2c_config,
    );

    let enable_led = Output::new(p.PC4, Level::Low, Speed::Low);
    let speedometer_led = Output::new(p.PC5, Level::Low, Speed::Low);

    let dir_button = ExtiInput::new(p.PA10, p.EXTI10, Pull::Up, ExtiIrqs);
    let accel_button = ExtiInput::new(p.PA8, p.EXTI8, Pull::Up, ExtiIrqs);
    let brake_button = ExtiInput::new(p.PA9, p.EXTI9, Pull::Up, ExtiIrqs);

    spawner.spawn(temp::temp_task(i2c).unwrap());

    spawner.spawn(button::button_task(dir_button, accel_button, brake_button).unwrap());
    spawner.spawn(potentiometer::potentiometer_task(adc).unwrap());
    spawner.spawn(minicar::state_machine_task().unwrap());
    spawner.spawn(led::led_task(enable_led, speedometer_led).unwrap());

    core::future::pending::<()>().await;
}

#[exception]
unsafe fn HardFault(_info: &ExceptionFrame) -> ! {
    SCB::sys_reset();
}
