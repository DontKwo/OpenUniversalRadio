#pragma once

#include "../include/our_fw_sdk.hpp"

#include <array>
#include <cstdio>

namespace our_fw::custom {

// Minimal custom app demonstrating 1-macro registration with OurAppFramework.
class WeatherAlertApp final : public OurApp {
public:
    const char* id() const override {
        return "custom.weather_alert";
    }
    const char* title() const override {
        return "NOAA Weather";
    }
    void on_enter(RadioBus& bus) override {
        bus.sx1262.configure(static_cast<uint64_t>(channels_khz_[channel_index_]) * 1000ULL, 0);
    }
    void on_event(RadioBus& bus, const RadioEvent& event) override {
        if (event.type == EventType::KnobTurn && event.delta != 0) {
            const size_t total = channels_khz_.size();
            const int32_t offset = (event.delta % static_cast<int32_t>(total)) + static_cast<int32_t>(total);
            channel_index_ = (channel_index_ + static_cast<size_t>(offset)) % total;
            bus.sx1262.configure(static_cast<uint64_t>(channels_khz_[channel_index_]) * 1000ULL, 0);
        }
    }
    void on_render(const RadioBus& bus, OurCanvas& canvas) override {
        canvas.clear();
        canvas.draw_text(0, title());
        std::array<char, 48> line_buf{};
        const unsigned long freq_khz = static_cast<unsigned long>(bus.sx1262.freq_hz() / 1000ULL);
        std::snprintf(line_buf.data(), line_buf.size(), "WX Ch %zu: %lu kHz", channel_index_ + 1U, freq_khz);
        canvas.draw_text(1, line_buf.data());
    }

private:
    static constexpr std::array<uint32_t, 7> channels_khz_{162400, 162425, 162450, 162475, 162500, 162525, 162550};
    size_t channel_index_{0};
};

}  // namespace our_fw::custom

REGISTER_OUR_APP(our_fw::custom::WeatherAlertApp)
