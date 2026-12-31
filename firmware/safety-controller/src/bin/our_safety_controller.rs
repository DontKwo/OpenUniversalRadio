//! RP2040 hardware entry point driving the PA safety interlock state machine.
#![no_std]
#![no_main]

use core::convert::Infallible;
use embedded_hal::digital::{InputPin, OutputPin};
use panic_halt as _;
use rp2040_hal as hal;

use hal::clocks::init_clocks_and_plls;
use hal::gpio::Pins;
use hal::pac;
use hal::sio::Sio;
use hal::watchdog::Watchdog;
use our_safety_controller::{
    DefaultSafetyHook, Rp2040SafetyPins, SafetyController, SafetyInputs, SafetyLimits,
};

#[link_section = ".boot2"]
#[used]
pub static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

fn pin_high(res: Result<bool, Infallible>) -> bool {
    res.unwrap_or(false)
}

#[hal::entry]
fn main() -> ! {
    let mut pac_periph = pac::Peripherals::take().unwrap_or_else(|| loop {
        cortex_m::asm::wfe();
    });
    let core_periph = pac::CorePeripherals::take().unwrap_or_else(|| loop {
        cortex_m::asm::wfe();
    });
    let mut watchdog = Watchdog::new(pac_periph.WATCHDOG);

    // 12 MHz crystal oscillator standard on Raspberry Pi Pico / RP2040 reference boards.
    let clocks = init_clocks_and_plls(
        12_000_000,
        pac_periph.XOSC,
        pac_periph.CLOCKS,
        pac_periph.PLL_SYS,
        pac_periph.PLL_USB,
        &mut pac_periph.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap_or_else(|| loop {
        cortex_m::asm::wfe();
    });

    let sys_hz = hal::Clock::freq(&clocks.system_clock).to_Hz();
    let mut delay = cortex_m::delay::Delay::new(core_periph.SYST, sys_hz);
    let sio = Sio::new(pac_periph.SIO);
    let pins = Pins::new(
        pac_periph.IO_BANK0,
        pac_periph.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac_periph.RESETS,
    );

    // Initialize outputs in safe de-energized state before starting control loop.
    let mut wdi_out = pins.gpio2.into_push_pull_output();
    let mut pa_key_out = pins.gpio3.into_push_pull_output();
    let mut swr_latch_in = pins.gpio4.into_pull_up_input();
    let mut swr_reset_out = pins.gpio5.into_push_pull_output();
    let mut relay_dummy_sense = pins.gpio6.into_pull_up_input();
    let mut arm_switch_in = pins.gpio11.into_pull_down_input();
    let mut interlock_sense_in = pins.gpio12.into_pull_down_input();
    let mut heartbeat_in = pins.gpio13.into_pull_down_input();
    let mut tr_relay_out = pins.gpio14.into_push_pull_output();
    let mut dummy_load_relay_out = pins.gpio15.into_push_pull_output();
    let mut relay_antenna_sense = pins.gpio16.into_pull_up_input();
    let mut led_fault_out = pins.gpio17.into_push_pull_output();
    let mut led_tx_out = pins.gpio18.into_push_pull_output();

    let _ = pa_key_out.set_low();
    let _ = swr_reset_out.set_low();
    let _ = tr_relay_out.set_low();
    let _ = dummy_load_relay_out.set_high();

    let mut controller = SafetyController::new(
        SafetyLimits::default(),
        DefaultSafetyHook,
        Rp2040SafetyPins::canonical(),
    );
    let mut prev_hb = pin_high(heartbeat_in.is_high());
    let mut hb_age_ms: u32 = 0;
    let mut wdi_state = false;

    loop {
        let hb_now = pin_high(heartbeat_in.is_high());
        if hb_now != prev_hb {
            prev_hb = hb_now;
            hb_age_ms = 0;
        } else {
            hb_age_ms = hb_age_ms.saturating_add(1);
        }

        let inputs = SafetyInputs {
            heartbeat_age_ms: hb_age_ms,
            arm_switch_closed: pin_high(arm_switch_in.is_high()),
            interlock_loop_closed: pin_high(interlock_sense_in.is_high()),
            analog_swr_latched: pin_high(swr_latch_in.is_high()),
            swr_ratio_x100: 100,
            relay_dummy_load_sensed: pin_high(relay_dummy_sense.is_low()),
            relay_antenna_sensed: pin_high(relay_antenna_sense.is_low()),
            requested_route_dummy_load: true,
            pa_temp_deci_c: 250,
            supply_mv: 13_800,
            tx_requested: false,
            elapsed_keyed_ms: 0,
        };
        let outputs = controller.tick(&inputs);

        if outputs.pa_key_asserted {
            let _ = pa_key_out.set_high();
        } else {
            let _ = pa_key_out.set_low();
        }
        if outputs.tr_relay_tx {
            let _ = tr_relay_out.set_high();
        } else {
            let _ = tr_relay_out.set_low();
        }
        if outputs.dummy_load_relay {
            let _ = dummy_load_relay_out.set_high();
        } else {
            let _ = dummy_load_relay_out.set_low();
        }
        if outputs.status_led_fault {
            let _ = led_fault_out.set_high();
        } else {
            let _ = led_fault_out.set_low();
        }
        if outputs.status_led_tx {
            let _ = led_tx_out.set_high();
        } else {
            let _ = led_tx_out.set_low();
        }
        if outputs.watchdog_kick_allowed {
            wdi_state = !wdi_state;
            if wdi_state {
                let _ = wdi_out.set_high();
            } else {
                let _ = wdi_out.set_low();
            }
        }
        delay.delay_ms(1);
    }
}
