#include "../src/hal_drivers.hpp"
#include "../apps/builtin_apps.hpp"

#include "../apps/example_custom_app.hpp"
#include <cstdio>

#include <cstring>
#include <string_view>

namespace {

bool test_app_registration() {
    const auto& registry = our_fw::AppRegistry::instance();
    if (registry.count() < 6U) {
        std::fprintf(stderr, "FAIL: expected >= 6 apps, got %zu\n", registry.count());
        return false;
    }
    bool found_custom = false;
    for (size_t idx = 0; idx < registry.count(); ++idx) {
        our_fw::OurApp* app = registry.app_at(idx);
        if (app == nullptr) {
            return false;
        }
        if (std::string_view(app->id()) == "custom.weather_alert") {
            found_custom = true;
        }
    }
    if (!found_custom) {
        std::fprintf(stderr, "FAIL: custom app not registered via REGISTER_OUR_APP\n");
        return false;
    }
    return true;
}

bool test_si5351_lpf_guard() {
    our_fw::Si5351Driver si5351;
    // Must refuse TX when no LPF is engaged.
    if (si5351.enable_tx_output(7030000ULL)) {
        std::fprintf(stderr, "FAIL: Si5351 permitted TX without LPF engaged\n");
        return false;
    }
    if (si5351.is_tx_enabled() || si5351.last_error() != "LPF_NOT_ENGAGED") {
        std::fprintf(stderr, "FAIL: Si5351 missing expected LPF_NOT_ENGAGED error\n");
        return false;
    }

    // Must refuse TX when wrong band LPF is engaged (7 MHz LPF for 14 MHz TX).
    si5351.set_lpf_engaged(7U);
    if (si5351.enable_tx_output(14074000ULL)) {
        std::fprintf(stderr, "FAIL: Si5351 permitted 14 MHz TX on 7 MHz LPF\n");
        return false;
    }
    if (si5351.last_error() != "LPF_BAND_MISMATCH") {
        std::fprintf(stderr, "FAIL: Si5351 missing LPF_BAND_MISMATCH error\n");
        return false;
    }

    // Must fail 2nd-harmonic check: 14 MHz LPF cannot safely transmit 7.03 MHz.
    si5351.set_lpf_engaged(14U);
    if (si5351.enable_tx_output(7030000ULL)) {
        std::fprintf(stderr, "FAIL: Si5351 permitted 7 MHz TX on 14 MHz LPF (2nd harmonic risk)\n");
        return false;
    }

    // Must succeed when matching LPF is engaged.
    si5351.set_lpf_engaged(7U);
    if (!si5351.enable_tx_output(7030000ULL) || !si5351.is_tx_enabled()) {
        std::fprintf(stderr, "FAIL: Si5351 refused TX even with matching 7 MHz LPF\n");
        return false;
    }
    si5351.disengage_lpf();
    if (si5351.is_tx_enabled()) {
        std::fprintf(stderr, "FAIL: Si5351 did not drop TX when LPF disengaged\n");
        return false;
    }
    return true;
}

bool test_ota_ab_rollback_and_confirm() {
    our_fw::OtaManager ota;
    if (ota.active_slot() != our_fw::OtaSlot::SlotA) {
        return false;
    }

    // Stage Slot B and fail to confirm across 3 consecutive boots -> auto rollback to Slot A.
    ota.stage_update(our_fw::OtaSlot::SlotB, 2U);
    if (ota.record_boot() != our_fw::OtaSlot::SlotB) {
        return false;
    }
    if (ota.record_boot() != our_fw::OtaSlot::SlotB) {
        return false;
    }
    if (ota.record_boot() != our_fw::OtaSlot::SlotA || !ota.rolled_back()) {
        std::fprintf(stderr, "FAIL: OTA manager did not roll back to Slot A on 3rd unconfirmed boot\n");
        return false;
    }

    // Stage Slot B again and call mark_boot_valid() on boot 1 -> Slot B stays active.
    ota.stage_update(our_fw::OtaSlot::SlotB, 3U);
    if (ota.record_boot() != our_fw::OtaSlot::SlotB) {
        return false;
    }
    ota.mark_boot_valid();
    if (ota.record_boot() != our_fw::OtaSlot::SlotB || ota.rolled_back() || !ota.boot_confirmed()) {
        std::fprintf(stderr, "FAIL: OTA manager failed to persist confirmed Slot B\n");
        return false;
    }
    return true;
}

bool test_drivers_and_app_lifecycle() {
    our_fw::RadioBus bus;
    our_fw::OurCanvas canvas;
    const auto& registry = our_fw::AppRegistry::instance();

    for (size_t idx = 0; idx < registry.count(); ++idx) {
        our_fw::OurApp* app = registry.app_at(idx);
        app->on_enter(bus);
        app->on_event(bus, {our_fw::EventType::KnobTurn, 1, 100});
        app->on_render(bus, canvas);
        if (canvas.line_count() == 0U || canvas.line(0) != app->title()) {
            std::fprintf(stderr, "FAIL: app %s did not render title\n", app->id());
            return false;
        }
    }

    // Verify SX1262 LoRa loopback.
    const char ping[] = "OUR-SIM-LORA";
    if (!bus.sx1262.configure(915000000ULL, 22)) {
        return false;
    }
    if (!bus.sx1262.send_packet(reinterpret_cast<const uint8_t*>(ping), sizeof(ping) - 1U)) {
        return false;
    }
    uint8_t rx_buf[32]{};
    const size_t rx_len = bus.sx1262.poll_rx(rx_buf, sizeof(rx_buf));
    if (rx_len != sizeof(ping) - 1U || std::memcmp(rx_buf, ping, rx_len) != 0) {
        std::fprintf(stderr, "FAIL: SX1262 loopback mismatch\n");
        return false;
    }
    return true;
}

bool has_unique_pins(const our_fw::hal::BoardPinMap& pin_map, uint8_t max_gpio) {
    const auto pins = pin_map.all_pins();
    for (size_t idx = 0; idx < pins.size(); ++idx) {
        if (pins[idx] > max_gpio) {
            return false;
        }
        for (size_t other = idx + 1U; other < pins.size(); ++other) {
            if (pins[idx] == pins[other]) {
                return false;
            }
        }
    }
    return true;
}

bool test_board_pin_maps() {
    using our_fw::hal::ESP32S3_PINS;
    using our_fw::hal::RP2040_PINS;
    if (!has_unique_pins(ESP32S3_PINS, 48U)) {
        std::fprintf(stderr, "FAIL: ESP32-S3 pin map has duplicate or invalid GPIO\n");
        return false;
    }
    if (!has_unique_pins(RP2040_PINS, 28U)) {
        std::fprintf(stderr, "FAIL: RP2040 pin map has duplicate or invalid GPIO\n");
        return false;
    }
    const bool sch006_ok = (ESP32S3_PINS.i2c_sda_gpio == 8U) &&
        (ESP32S3_PINS.i2c_scl_gpio == 9U) &&
        (ESP32S3_PINS.lpf_sel_0_gpio == 6U) &&
        (ESP32S3_PINS.lpf_sel_1_gpio == 7U) &&
        (ESP32S3_PINS.ptt_in_gpio == 17U) &&
        (ESP32S3_PINS.tx_kill_sense_gpio == 18U) &&
        (ESP32S3_PINS.vbat_adc_gpio == 4U) &&
        (ESP32S3_PINS.encoder_a_gpio == 1U);
    if (!sch006_ok) {
        std::fprintf(stderr, "FAIL: ESP32-S3 pin map diverged from schematic OUR-SCH-006\n");
        return false;
    }
    for (uint8_t pin : ESP32S3_PINS.all_pins()) {
        if ((pin >= 35U && pin <= 37U) || pin == 19U || pin == 20U) {
            std::fprintf(stderr, "FAIL: ESP32-S3 pin %u conflicts with Octal PSRAM or USB D-/D+\n", pin);
            return false;
        }
    }
    return true;
}

}  // namespace

int main() {
    const bool ok = test_app_registration() &&
        test_si5351_lpf_guard() &&
        test_ota_ab_rollback_and_confirm() &&
        test_drivers_and_app_lifecycle() &&
        test_board_pin_maps();
    if (!ok) {
        std::fprintf(stderr, "Lite-MCU simulator tests FAILED\n");
        return 1;
    }
    std::fprintf(stdout, "Lite-MCU simulator tests PASSED (board=%s, apps=%zu)\n",
                 our_fw::hal::ACTIVE_BOARD_NAME,
                 our_fw::AppRegistry::instance().count());
    return 0;
}
