use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RfExposureInput {
    pub power_w: f64,
    pub antenna_gain_dbi: f64,
    pub freq_hz: f64,
    pub ground_reflection: bool,
    pub duty_cycle: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RfExposureResult {
    pub eirp_w: f64,
    pub average_eirp_w: f64,
    pub mpe_controlled_w_m2: f64,
    pub mpe_uncontrolled_w_m2: f64,
    pub controlled_safe_distance_m: f64,
    pub uncontrolled_safe_distance_m: f64,
    pub power_density_at_1m_w_m2: f64,
    pub citation: String,
}

pub fn rf_exposure_oet65(input: &RfExposureInput) -> RfExposureResult {
    let f_mhz = (input.freq_hz / 1e6).clamp(0.3, 100_000.0);
    let gain_lin = 10.0_f64.powf(input.antenna_gain_dbi / 10.0);
    let eirp_w = input.power_w.max(0.0) * gain_lin;
    let duty = input.duty_cycle.clamp(0.01, 1.0);
    let average_eirp_w = eirp_w * duty;

    // FCC OET Bulletin 65 Table 1 MPE limits converted from mW/cm^2 to W/m^2 (* 10.0)
    let mpe_ctrl_mw_cm2 = if f_mhz < 3.0 {
        100.0
    } else if f_mhz < 30.0 {
        900.0 / (f_mhz * f_mhz)
    } else if f_mhz < 300.0 {
        1.0
    } else if f_mhz < 1500.0 {
        f_mhz / 300.0
    } else {
        5.0
    };
    let mpe_unctrl_mw_cm2 = if f_mhz < 1.34 {
        100.0
    } else if f_mhz < 3.0 {
        180.0 / (f_mhz * f_mhz)
    } else if f_mhz < 30.0 {
        180.0 / (f_mhz * f_mhz)
    } else if f_mhz < 300.0 {
        0.2
    } else if f_mhz < 1500.0 {
        f_mhz / 1500.0
    } else {
        1.0
    };

    let mpe_controlled_w_m2 = mpe_ctrl_mw_cm2 * 10.0;
    let mpe_uncontrolled_w_m2 = mpe_unctrl_mw_cm2 * 10.0;
    let refl_factor = if input.ground_reflection { 2.56 } else { 1.0 };

    let safe_dist = |mpe: f64| -> f64 {
        if average_eirp_w <= 0.0 {
            0.0
        } else {
            ((average_eirp_w * refl_factor) / (4.0 * PI * mpe)).sqrt()
        }
    };

    let power_density_at_1m_w_m2 = (average_eirp_w * refl_factor) / (4.0 * PI);

    RfExposureResult {
        eirp_w,
        average_eirp_w,
        mpe_controlled_w_m2,
        mpe_uncontrolled_w_m2,
        controlled_safe_distance_m: safe_dist(mpe_controlled_w_m2),
        uncontrolled_safe_distance_m: safe_dist(mpe_uncontrolled_w_m2),
        power_density_at_1m_w_m2,
        citation: "FCC OET Bulletin 65 (Table 1 MPE, 1.6x E-field ground reflection)"
            .to_string(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkBudgetInput {
    pub tx_power_dbm: f64,
    pub tx_gain_dbi: f64,
    pub tx_loss_db: f64,
    pub rx_gain_dbi: f64,
    pub rx_loss_db: f64,
    pub freq_hz: f64,
    pub distance_m: f64,
    pub required_snr_db: f64,
    pub bandwidth_hz: f64,
    pub noise_figure_db: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkBudgetResult {
    pub eirp_dbm: f64,
    pub free_space_path_loss_db: f64,
    pub rx_power_dbm: f64,
    pub noise_floor_dbm: f64,
    pub snr_db: f64,
    pub link_margin_db: f64,
    pub feasible: bool,
}

pub fn link_budget(input: &LinkBudgetInput) -> LinkBudgetResult {
    let c = 299_792_458.0_f64;
    let d = input.distance_m.max(0.1);
    let f = input.freq_hz.max(1.0);
    let fspl = 20.0 * ((4.0 * PI * d * f) / c).log10();
    let eirp_dbm = input.tx_power_dbm + input.tx_gain_dbi - input.tx_loss_db;
    let rx_power_dbm = eirp_dbm - fspl + input.rx_gain_dbi - input.rx_loss_db;
    let noise_floor_dbm = -174.0 + 10.0 * input.bandwidth_hz.max(1.0).log10() + input.noise_figure_db;
    let snr_db = rx_power_dbm - noise_floor_dbm;
    let link_margin_db = snr_db - input.required_snr_db;
    LinkBudgetResult {
        eirp_dbm,
        free_space_path_loss_db: fspl,
        rx_power_dbm,
        noise_floor_dbm,
        snr_db,
        link_margin_db,
        feasible: link_margin_db >= 0.0,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerBudgetInput {
    pub rf_power_w: f64,
    pub efficiency: f64,
    pub supply_v: f64,
    pub cable_awg: u8,
    pub cable_length_m: f64,
    pub battery_wh: f64,
    pub duty_cycle: f64,
    pub ambient_temp_c: f64,
    pub heatsink_c_per_w: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerBudgetResult {
    pub dc_input_w: f64,
    pub peak_current_a: f64,
    pub avg_current_a: f64,
    pub wire_resistance_ohm: f64,
    pub voltage_drop_v: f64,
    pub load_voltage_v: f64,
    pub battery_runtime_hours: f64,
    pub heat_dissipation_w: f64,
    pub heatsink_temp_c: f64,
    pub warnings: Vec<String>,
}

pub fn power_budget(input: &PowerBudgetInput) -> PowerBudgetResult {
    let eff = input.efficiency.clamp(0.05, 0.95);
    let dc_input_w = input.rf_power_w.max(0.0) / eff;
    let v = input.supply_v.max(1.0);
    let duty = input.duty_cycle.clamp(0.05, 1.0);
    let peak_current_a = dc_input_w / v;
    let avg_current_a = peak_current_a * duty;

    // Annealed copper resistance ohm/m by AWG, 2x for positive + negative round-trip
    let ohm_per_m = match input.cable_awg {
        0..=6 => 0.0013,
        7..=8 => 0.00206,
        9..=10 => 0.00328,
        11..=12 => 0.00521,
        13..=14 => 0.00829,
        15..=16 => 0.01318,
        17..=18 => 0.02095,
        _ => 0.0333,
    };
    let wire_resistance_ohm = 2.0 * input.cable_length_m.max(0.0) * ohm_per_m;
    let voltage_drop_v = peak_current_a * wire_resistance_ohm;
    let load_voltage_v = (v - voltage_drop_v).max(0.0);

    let avg_dc_w = dc_input_w * duty;
    let battery_runtime_hours = if avg_dc_w > 0.1 {
        input.battery_wh.max(0.0) / avg_dc_w
    } else {
        999.0
    };

    let heat_dissipation_w = (dc_input_w - input.rf_power_w.max(0.0)) * duty;
    let heatsink_temp_c = input.ambient_temp_c + heat_dissipation_w * input.heatsink_c_per_w.max(0.05);

    let mut warnings = Vec::new();
    if voltage_drop_v > v * 0.05 {
        warnings.push(format!(
            "Voltage drop {:.2} V exceeds 5% of {:.1} V supply; use heavier AWG cable.",
            voltage_drop_v, v
        ));
    }
    if heatsink_temp_c > 70.0 {
        warnings.push(format!(
            "Predicted heatsink temperature {:.1} C approaches thermal cutoff; add forced-air cooling.",
            heatsink_temp_c
        ));
    }

    PowerBudgetResult {
        dc_input_w,
        peak_current_a,
        avg_current_a,
        wire_resistance_ohm,
        voltage_drop_v,
        load_voltage_v,
        battery_runtime_hours,
        heat_dissipation_w,
        heatsink_temp_c,
        warnings,
    }
}
