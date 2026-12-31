#pragma once

#include "../include/our_fw_sdk.hpp"

#include <array>
#include <cstdio>

namespace our_fw::apps {

class BroadcastReceiverApp final : public OurApp {
public:
    const char* id() const override {
        return "builtin.broadcast_rx";
    }
    const char* title() const override {
        return "Broadcast RX";
    }
    void on_enter(RadioBus& bus) override {
        bus.si4732.tune_khz(freq_khz_, mode_);
    }
    void on_event(RadioBus& bus, const RadioEvent& event) override {
        if (event.type == EventType::KnobTurn) {
            const int32_t step_khz = (mode_ == BroadcastMode::Fm) ? 100 : 5;
            const int32_t min_khz = (mode_ == BroadcastMode::Fm) ? 64000 : 150;
            const int32_t max_khz = (mode_ == BroadcastMode::Fm) ? 108000 : 30000;
            const int32_t raw_khz = static_cast<int32_t>(freq_khz_) + event.delta * step_khz;
            const int32_t clamped_khz = std::clamp(raw_khz, min_khz, max_khz);
            freq_khz_ = static_cast<uint32_t>(clamped_khz);
            bus.si4732.tune_khz(freq_khz_, mode_);
        } else if (event.type == EventType::ButtonBand) {
            mode_ = (mode_ == BroadcastMode::Fm) ? BroadcastMode::Sw : BroadcastMode::Fm;
            freq_khz_ = (mode_ == BroadcastMode::Fm) ? 98500U : 7200U;
            bus.si4732.tune_khz(freq_khz_, mode_);
        }
    }
    void on_render(const RadioBus& bus, OurCanvas& canvas) override {
        canvas.clear();
        canvas.draw_text(0, title());
        std::array<char, 48> line_buf{};
        std::snprintf(line_buf.data(), line_buf.size(), "Freq: %lu kHz", static_cast<unsigned long>(bus.si4732.freq_khz()));
        canvas.draw_text(1, line_buf.data());
        std::snprintf(line_buf.data(), line_buf.size(), "RSSI: %u dBuV  SNR: %u dB", bus.si4732.rssi_dbuv(), bus.si4732.snr_db());
        canvas.draw_text(2, line_buf.data());
        canvas.draw_signal_bar(std::min<uint8_t>(100U, bus.si4732.rssi_dbuv() * 2U));
    }

private:
    uint32_t freq_khz_{98500};
    BroadcastMode mode_{BroadcastMode::Fm};
};

class BeaconTxApp final : public OurApp {
public:
    const char* id() const override {
        return "builtin.beacon_tx";
    }
    const char* title() const override {
        return "Si5351 Beacon";
    }
    void on_enter(RadioBus& bus) override {
        bus.si5351.disable_tx_output();
    }
    void on_event(RadioBus& bus, const RadioEvent& event) override {
        if (event.type == EventType::ButtonBand) {
            bus.si5351.set_lpf_engaged(7U);
        } else if (event.type == EventType::PttPressed && bus.tx_permitted) {
            bus.si5351.enable_tx_output(tx_freq_hz_);
        } else if (event.type == EventType::PttReleased) {
            bus.si5351.disable_tx_output();
        }
    }
    void on_render(const RadioBus& bus, OurCanvas& canvas) override {
        canvas.clear();
        canvas.draw_text(0, title());
        canvas.draw_text(1, bus.si5351.is_lpf_engaged() ? "LPF: 7 MHz ENGAGED" : "LPF: NONE (TX LOCKED)");
        canvas.draw_text(2, bus.si5351.is_tx_enabled() ? "TX: KEYED" : "TX: IDLE");
    }

private:
    uint64_t tx_freq_hz_{7030000ULL};
};

class LoraMessengerApp final : public OurApp {
public:
    const char* id() const override {
        return "builtin.lora_msg";
    }
    const char* title() const override {
        return "LoRa Packet";
    }
    void on_enter(RadioBus& bus) override {
        bus.sx1262.configure(915000000ULL, 14);
    }
    void on_event(RadioBus& bus, const RadioEvent& event) override {
        if (event.type == EventType::ButtonSelect && bus.tx_permitted) {
            const char msg[] = "OUR-PING";
            bus.sx1262.send_packet(reinterpret_cast<const uint8_t*>(msg), sizeof(msg) - 1U);
        }
    }
    void on_render(const RadioBus& bus, OurCanvas& canvas) override {
        canvas.clear();
        canvas.draw_text(0, title());
        std::array<char, 48> line_buf{};
        std::snprintf(line_buf.data(), line_buf.size(), "915 MHz  TX count: %lu", static_cast<unsigned long>(bus.sx1262.tx_packet_count()));
        canvas.draw_text(1, line_buf.data());
    }
};

class BandScannerApp final : public OurApp {
public:
    const char* id() const override {
        return "builtin.band_scanner";
    }
    const char* title() const override {
        return "Band Scanner";
    }
    void on_enter(RadioBus& bus) override {
        bus.si4732.tune_khz(scan_khz_, BroadcastMode::Fm);
    }
    void on_event(RadioBus& bus, const RadioEvent& event) override {
        if (event.type == EventType::Tick) {
            scan_khz_ += 200U;
            if (scan_khz_ > 107900U) {
                scan_khz_ = 88100U;
            }
            bus.si4732.tune_khz(scan_khz_, BroadcastMode::Fm);
        }
    }
    void on_render(const RadioBus& bus, OurCanvas& canvas) override {
        canvas.clear();
        canvas.draw_text(0, title());
        std::array<char, 48> line_buf{};
        std::snprintf(line_buf.data(), line_buf.size(), "Scan: %lu kHz", static_cast<unsigned long>(bus.si4732.freq_khz()));
        canvas.draw_text(1, line_buf.data());
        canvas.draw_signal_bar(bus.si4732.rssi_dbuv());
    }

private:
    uint32_t scan_khz_{88100};
};

class OtaDiagnosticsApp final : public OurApp {
public:
    const char* id() const override {
        return "builtin.ota_diag";
    }
    const char* title() const override {
        return "System & OTA";
    }
    void on_enter(RadioBus& /*bus*/) override {}
    void on_event(RadioBus& bus, const RadioEvent& event) override {
        if (event.type == EventType::ButtonSelect) {
            bus.ota.mark_boot_valid();
        }
    }
    void on_render(const RadioBus& bus, OurCanvas& canvas) override {
        canvas.clear();
        canvas.draw_text(0, title());
        const char* slot_name = (bus.ota.active_slot() == OtaSlot::SlotA) ? "Slot A" : "Slot B";
        std::array<char, 48> line_buf{};
        std::snprintf(line_buf.data(), line_buf.size(), "Active: %s  Valid: %s", slot_name, bus.ota.boot_confirmed() ? "YES" : "NO");
        canvas.draw_text(1, line_buf.data());
    }
};

}  // namespace our_fw::apps

REGISTER_OUR_APP(our_fw::apps::BroadcastReceiverApp)
REGISTER_OUR_APP(our_fw::apps::BeaconTxApp)
REGISTER_OUR_APP(our_fw::apps::LoraMessengerApp)
REGISTER_OUR_APP(our_fw::apps::BandScannerApp)
REGISTER_OUR_APP(our_fw::apps::OtaDiagnosticsApp)
