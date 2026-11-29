#include "hal_drivers.hpp"
#include "builtin_apps.hpp"

#include "example_custom_app.hpp"
#include <cstddef>

namespace {

our_fw::RadioBus g_radio_bus;
our_fw::OurCanvas g_canvas;
size_t g_active_app_index = 0U;

void firmware_init() {
    g_radio_bus.ota.record_boot();
    g_radio_bus.ota.mark_boot_valid();
    our_fw::OurApp* first_app = our_fw::AppRegistry::instance().app_at(g_active_app_index);
    if (first_app != nullptr) {
        first_app->on_enter(g_radio_bus);
        first_app->on_render(g_radio_bus, g_canvas);
    }
}

void firmware_step(const our_fw::RadioEvent& event) {
    our_fw::OurApp* current_app = our_fw::AppRegistry::instance().app_at(g_active_app_index);
    if (current_app != nullptr) {
        current_app->on_event(g_radio_bus, event);
        current_app->on_render(g_radio_bus, g_canvas);
    }
}

}  // namespace

#if defined(ARDUINO)
void setup() {
    firmware_init();
}

void loop() {
    our_fw::RadioEvent tick_event{our_fw::EventType::Tick, 0, 50};
    firmware_step(tick_event);
}
#else
int main() {
    firmware_init();
    our_fw::RadioEvent tick_event{our_fw::EventType::Tick, 0, 50};
    firmware_step(tick_event);
    return (our_fw::AppRegistry::instance().count() >= 6U && g_radio_bus.ota.boot_confirmed()) ? 0 : 1;
}
#endif
