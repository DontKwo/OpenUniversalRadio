//! RP2040 GPIO pin mapping aligned with OUR-SCH-003 (GP12=PC817 interlock, GP13=heartbeat, GP29=VSYS/3).
//! External analog FWD/REV ADC lines (GP26/GP27) and GP28 use 1 kohm + BAT54S 3.3V clamps.

/// Complete hardware pin assignment matching the DE-9 amplifier interface and analog SWR latch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rp2040SafetyPins {
    pub host_uart_tx_gpio: u8,
    pub host_uart_rx_gpio: u8,
    pub host_heartbeat_in_gpio: u8,
    pub arm_switch_in_gpio: u8,
    pub interlock_sense_in_gpio: u8,
    pub swr_analog_latch_in_gpio: u8,
    pub swr_latch_reset_out_gpio: u8,
    pub pa_key_out_gpio: u8,
    pub tr_relay_out_gpio: u8,
    pub dummy_load_relay_out_gpio: u8,
    pub relay_dummy_sense_in_gpio: u8,
    pub relay_antenna_sense_in_gpio: u8,
    pub watchdog_wdi_out_gpio: u8,
    pub led_fault_out_gpio: u8,
    pub led_tx_out_gpio: u8,
    pub band_bcd_0_out_gpio: u8,
    pub band_bcd_1_out_gpio: u8,
    pub band_bcd_2_out_gpio: u8,
    pub band_bcd_3_out_gpio: u8,
    pub adc_fwd_power_gpio: u8,
    pub adc_ref_power_gpio: u8,
    pub adc_pa_temp_gpio: u8,
    pub adc_supply_mv_gpio: u8,
}

impl Default for Rp2040SafetyPins {
    fn default() -> Self {
        Self::canonical()
    }
}

impl Rp2040SafetyPins {
    /// Returns the canonical RP2040 GPIO assignment for the Safety Controller PCB.
    pub const fn canonical() -> Self {
        Self {
            host_uart_tx_gpio: 0,
            host_uart_rx_gpio: 1,
            watchdog_wdi_out_gpio: 2,
            pa_key_out_gpio: 3,
            swr_analog_latch_in_gpio: 4,
            swr_latch_reset_out_gpio: 5,
            relay_dummy_sense_in_gpio: 6,
            band_bcd_0_out_gpio: 7,
            band_bcd_1_out_gpio: 8,
            band_bcd_2_out_gpio: 9,
            band_bcd_3_out_gpio: 10,
            arm_switch_in_gpio: 11,
            interlock_sense_in_gpio: 12,
            host_heartbeat_in_gpio: 13,
            tr_relay_out_gpio: 14,
            dummy_load_relay_out_gpio: 15,
            relay_antenna_sense_in_gpio: 16,
            led_fault_out_gpio: 17,
            led_tx_out_gpio: 18,
            adc_fwd_power_gpio: 26,
            adc_ref_power_gpio: 27,
            adc_pa_temp_gpio: 28,
            adc_supply_mv_gpio: 29,
        }
    }

    /// Returns all assigned GPIO pin numbers for static uniqueness validation.
    pub const fn all_pins(&self) -> [u8; 23] {
        [
            self.host_uart_tx_gpio,
            self.host_uart_rx_gpio,
            self.host_heartbeat_in_gpio,
            self.arm_switch_in_gpio,
            self.interlock_sense_in_gpio,
            self.swr_analog_latch_in_gpio,
            self.swr_latch_reset_out_gpio,
            self.pa_key_out_gpio,
            self.tr_relay_out_gpio,
            self.dummy_load_relay_out_gpio,
            self.relay_dummy_sense_in_gpio,
            self.relay_antenna_sense_in_gpio,
            self.watchdog_wdi_out_gpio,
            self.led_fault_out_gpio,
            self.led_tx_out_gpio,
            self.band_bcd_0_out_gpio,
            self.band_bcd_1_out_gpio,
            self.band_bcd_2_out_gpio,
            self.band_bcd_3_out_gpio,
            self.adc_fwd_power_gpio,
            self.adc_ref_power_gpio,
            self.adc_pa_temp_gpio,
            self.adc_supply_mv_gpio,
        ]
    }
}
