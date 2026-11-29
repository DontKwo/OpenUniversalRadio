#pragma once

#include "our_fw_sdk.hpp"

#include <array>
#include <cstdio>

namespace our_fw::user {

// Copy this template into firmware/lite-mcu/apps/ and add custom radio logic.
class MyCustomApp final : public ::our_fw::OurApp {
public:
    const char* id() const override {
        return "custom.my_app";
    }
    const char* title() const override {
        return "My Custom App";
    }
    void on_enter(::our_fw::RadioBus& bus) override {
        bus.si4732.tune_khz(freq_khz_, ::our_fw::BroadcastMode::Fm);
    }
    void on_event(::our_fw::RadioBus& bus, const ::our_fw::RadioEvent& event) override {
        if (event.type == ::our_fw::EventType::KnobTurn) {
            const int32_t next_khz = static_cast<int32_t>(freq_khz_) + event.delta * 100;
            if (next_khz >= 88000 && next_khz <= 108000) {
                freq_khz_ = static_cast<uint32_t>(next_khz);
                bus.si4732.tune_khz(freq_khz_, ::our_fw::BroadcastMode::Fm);
            }
        }
    }
    void on_render(const ::our_fw::RadioBus& bus, ::our_fw::OurCanvas& canvas) override {
        canvas.clear();
        canvas.draw_text(0, title());
        std::array<char, 48> line_buf{};
        std::snprintf(line_buf.data(), line_buf.size(), "Tuned: %lu kHz", static_cast<unsigned long>(bus.si4732.freq_khz()));
        canvas.draw_text(1, line_buf.data());
    }

private:
    uint32_t freq_khz_{101100};
};

}  // namespace our_fw::user

REGISTER_OUR_APP(our_fw::user::MyCustomApp)
