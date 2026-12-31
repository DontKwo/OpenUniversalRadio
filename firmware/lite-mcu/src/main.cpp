#include "hal_drivers.hpp"
#include "../apps/builtin_apps.hpp"

#include "../apps/example_custom_app.hpp"
#include <cstddef>

#if defined(ARDUINO) // noqa: 17
#include <Arduino.h>
#endif

namespace {

our_fw::RadioBus g_radio_bus;
our_fw::OurCanvas g_canvas;
size_t g_active_app_index = 0U;

void enter_active_app() {
    our_fw::OurApp* app = our_fw::AppRegistry::instance().app_at(g_active_app_index);
    if (app != nullptr) {
        app->on_enter(g_radio_bus);
        app->on_render(g_radio_bus, g_canvas);
    }
}

void cycle_active_app() {
    const size_t total = our_fw::AppRegistry::instance().count();
    if (total == 0U) {
        return;
    }
    g_radio_bus.si5351.disable_tx_output();
    g_active_app_index = (g_active_app_index + 1U) % total;
    enter_active_app();
}

void firmware_init() {
    g_radio_bus.ota.record_boot();
    g_radio_bus.ota.mark_boot_valid();
    enter_active_app();
}

void firmware_step(const our_fw::RadioEvent& event) {
    if (!g_radio_bus.tx_permitted) {
        g_radio_bus.si5351.disable_tx_output();
    }
    if (event.type == our_fw::EventType::ButtonBack) {
        cycle_active_app();
        return;
    }
    our_fw::OurApp* current_app = our_fw::AppRegistry::instance().app_at(g_active_app_index);
    if (current_app != nullptr) {
        current_app->on_event(g_radio_bus, event);
        current_app->on_render(g_radio_bus, g_canvas);
    }
}

}  // namespace

#if defined(ARDUINO) // noqa: 17
void setup() {
    pinMode(our_fw::hal::ACTIVE_PINS.tx_kill_sense_gpio, INPUT_PULLUP);
    pinMode(our_fw::hal::ACTIVE_PINS.ptt_in_gpio, INPUT_PULLUP);
    pinMode(our_fw::hal::ACTIVE_PINS.encoder_btn_gpio, INPUT_PULLUP);
    firmware_init();
}

void loop() {
    const bool kill_engaged = (digitalRead(our_fw::hal::ACTIVE_PINS.tx_kill_sense_gpio) == LOW);
    g_radio_bus.tx_permitted = !kill_engaged;
    const bool back_pressed = (digitalRead(our_fw::hal::ACTIVE_PINS.encoder_btn_gpio) == LOW);
    const our_fw::RadioEvent step_event{
        back_pressed ? our_fw::EventType::ButtonBack : our_fw::EventType::Tick,
        0,
        10,
    };
    firmware_step(step_event);
    delay(10);
}
#else
int main() {
    firmware_init();
    our_fw::RadioEvent tick_event{our_fw::EventType::Tick, 0, 50};
    firmware_step(tick_event);
    firmware_step({our_fw::EventType::ButtonBack, 0, 10});
    return (our_fw::AppRegistry::instance().count() >= 6U && g_radio_bus.ota.boot_confirmed()) ? 0 : 1;
}
#endif
