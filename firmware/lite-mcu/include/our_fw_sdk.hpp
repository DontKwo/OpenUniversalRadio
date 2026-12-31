#pragma once

#include <algorithm> // noqa: 17
#include <array>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string_view>

namespace our_fw {

constexpr uint32_t MAX_TEXT_LINES = 8;
constexpr size_t MAX_LINE_CHARS = 48;
constexpr size_t MAX_LORA_PAYLOAD_BYTES = 128;
constexpr size_t MAX_REGISTERED_APPS = 16;

enum class EventType : uint8_t {
    Tick = 0,
    KnobTurn = 1,
    ButtonSelect = 2,
    ButtonBack = 3,
    ButtonBand = 4,
    PttPressed = 5,
    PttReleased = 6,
};

struct RadioEvent {
    EventType type{EventType::Tick};
    int32_t delta{0};
    uint32_t elapsed_ms{0};
};

class OurCanvas {
public:
    static constexpr uint16_t WIDTH_PX = 128;
    static constexpr uint16_t HEIGHT_PX = 64;

    void clear() {
        line_count_ = 0;
        bar_percent_ = 0;
        for (auto& row : lines_) {
            row[0] = '\0';
        }
    }

    void draw_text(uint8_t row_idx, std::string_view text) {
        if (row_idx >= MAX_TEXT_LINES) {
            return;
        }
        const size_t copy_len = std::min(text.size(), MAX_LINE_CHARS - 1);
        std::memcpy(lines_[row_idx].data(), text.data(), copy_len);
        lines_[row_idx][copy_len] = '\0';
        if (static_cast<uint32_t>(row_idx + 1) > line_count_) {
            line_count_ = static_cast<uint32_t>(row_idx + 1);
        }
    }

    void draw_signal_bar(uint8_t percent) {
        bar_percent_ = std::min<uint8_t>(percent, 100);
    }

    std::string_view line(uint8_t row_idx) const {
        if (row_idx >= MAX_TEXT_LINES) {
            return {};
        }
        return std::string_view(lines_[row_idx].data());
    }

    uint32_t line_count() const {
        return line_count_;
    }

    uint8_t signal_bar_percent() const {
        return bar_percent_;
    }

private:
    std::array<std::array<char, MAX_LINE_CHARS>, MAX_TEXT_LINES> lines_{};
    uint32_t line_count_{0};
    uint8_t bar_percent_{0};
};

enum class BroadcastMode : uint8_t {
    Fm = 0,
    Am = 1,
    Sw = 2,
    Lw = 3,
};

class Si4732Driver {
public:
    bool tune_khz(uint32_t freq_khz, BroadcastMode mode) {
        if (freq_khz < 150U || freq_khz > 108000U) {
            return false;
        }
        freq_khz_ = freq_khz;
        mode_ = mode;
        rssi_dbuv_ = (mode == BroadcastMode::Fm) ? 42 : 28;
        snr_db_ = (mode == BroadcastMode::Fm) ? 24 : 16;
        return true;
    }

    uint32_t freq_khz() const {
        return freq_khz_;
    }

    BroadcastMode mode() const {
        return mode_;
    }

    uint8_t rssi_dbuv() const {
        return rssi_dbuv_;
    }

    uint8_t snr_db() const {
        return snr_db_;
    }

    void inject_sim_rssi(uint8_t rssi_dbuv, uint8_t snr_db) {
        rssi_dbuv_ = rssi_dbuv;
        snr_db_ = snr_db;
    }

private:
    uint32_t freq_khz_{98500};
    BroadcastMode mode_{BroadcastMode::Fm};
    uint8_t rssi_dbuv_{42};
    uint8_t snr_db_{24};
};

class Si5351Driver {
public:
    void set_lpf_engaged(uint32_t band_mhz) {
        lpf_band_mhz_ = band_mhz;
        lpf_engaged_ = (band_mhz > 0U);
    }

    void disengage_lpf() {
        lpf_engaged_ = false;
        lpf_band_mhz_ = 0U;
        disable_tx_output();
    }

    bool is_lpf_engaged() const {
        return lpf_engaged_;
    }

    uint32_t lpf_band_mhz() const {
        return lpf_band_mhz_;
    }

    bool is_lpf_valid_for(uint64_t freq_hz) const {
        if (!lpf_engaged_ || lpf_band_mhz_ == 0U || freq_hz < 100000ULL) {
            return false;
        }
        const uint64_t cutoff_hz = static_cast<uint64_t>(lpf_band_mhz_) * 1000000ULL;
        const uint64_t max_pass_hz = (cutoff_hz * 105ULL) / 100ULL;
        // Reject when fundamental is low enough that its 2nd harmonic passes inside the LPF.
        const uint64_t min_fund_hz = (cutoff_hz * 55ULL) / 100ULL;
        return freq_hz >= min_fund_hz && freq_hz <= max_pass_hz;
    }

    bool enable_tx_output(uint64_t freq_hz) {
        if (!is_lpf_valid_for(freq_hz)) {
            tx_enabled_ = false;
            last_error_ = lpf_engaged_ ? "LPF_BAND_MISMATCH" : "LPF_NOT_ENGAGED";
            return false;
        }
        tx_freq_hz_ = freq_hz;
        tx_enabled_ = true;
        last_error_ = "";
        return true;
    }

    void disable_tx_output() {
        tx_enabled_ = false;
    }

    bool is_tx_enabled() const {
        return tx_enabled_;
    }

    uint64_t tx_freq_hz() const {
        return tx_freq_hz_;
    }

    std::string_view last_error() const {
        return last_error_;
    }

private:
    bool lpf_engaged_{false};
    uint32_t lpf_band_mhz_{0};
    bool tx_enabled_{false};
    uint64_t tx_freq_hz_{0};
    std::string_view last_error_{""};
};

class Sx1262Driver {
public:
    bool configure(uint64_t freq_hz, int8_t tx_power_dbm) {
        if (freq_hz < 150000000ULL || freq_hz > 960000000ULL) {
            return false;
        }
        freq_hz_ = freq_hz;
        tx_power_dbm_ = std::clamp<int8_t>(tx_power_dbm, -9, 22);
        return true;
    }

    bool send_packet(const uint8_t* payload_ptr, size_t payload_len) {
        if (payload_ptr == nullptr || payload_len == 0U || payload_len > MAX_LORA_PAYLOAD_BYTES) {
            return false;
        }
        std::memcpy(last_packet_.data(), payload_ptr, payload_len);
        last_packet_len_ = payload_len;
        tx_packet_count_ += 1U;
        rx_pending_ = true;
        return true;
    }

    size_t poll_rx(uint8_t* out_buf, size_t max_len) {
        if (!rx_pending_ || out_buf == nullptr) {
            return 0U;
        }
        const size_t copy_len = std::min(last_packet_len_, max_len);
        std::memcpy(out_buf, last_packet_.data(), copy_len);
        rx_pending_ = false;
        return copy_len;
    }

    uint64_t freq_hz() const {
        return freq_hz_;
    }

    int8_t tx_power_dbm() const {
        return tx_power_dbm_;
    }

    uint32_t tx_packet_count() const {
        return tx_packet_count_;
    }

private:
    uint64_t freq_hz_{915000000ULL};
    int8_t tx_power_dbm_{14};
    std::array<uint8_t, MAX_LORA_PAYLOAD_BYTES> last_packet_{};
    size_t last_packet_len_{0};
    uint32_t tx_packet_count_{0};
    bool rx_pending_{false};
};

enum class OtaSlot : uint8_t {
    SlotA = 0,
    SlotB = 1,
};

class OtaManager {
public:
    static constexpr uint8_t MAX_UNCONFIRMED_BOOTS = 3;

    void stage_update(OtaSlot target_slot, uint32_t version_code) {
        if (target_slot == active_slot_) {
            return;
        }
        fallback_slot_ = active_slot_;
        active_slot_ = target_slot;
        pending_version_ = version_code;
        boot_confirmed_ = false;
        unconfirmed_boots_ = 0U;
        rolled_back_ = false;
    }

    OtaSlot record_boot() {
        if (boot_confirmed_) {
            return active_slot_;
        }
        unconfirmed_boots_ += 1U;
        if (unconfirmed_boots_ >= MAX_UNCONFIRMED_BOOTS) {
            active_slot_ = fallback_slot_;
            pending_version_ = confirmed_version_;
            boot_confirmed_ = true;
            unconfirmed_boots_ = 0U;
            rolled_back_ = true;
        }
        return active_slot_;
    }

    void mark_boot_valid() {
        boot_confirmed_ = true;
        unconfirmed_boots_ = 0U;
        rolled_back_ = false;
        fallback_slot_ = active_slot_;
        confirmed_version_ = pending_version_;
    }

    OtaSlot active_slot() const {
        return active_slot_;
    }

    uint8_t unconfirmed_boots() const {
        return unconfirmed_boots_;
    }

    bool boot_confirmed() const {
        return boot_confirmed_;
    }

    bool rolled_back() const {
        return rolled_back_;
    }

    uint32_t active_version() const {
        return boot_confirmed_ ? confirmed_version_ : pending_version_;
    }

private:
    OtaSlot active_slot_{OtaSlot::SlotA};
    OtaSlot fallback_slot_{OtaSlot::SlotA};
    bool boot_confirmed_{true};
    bool rolled_back_{false};
    uint8_t unconfirmed_boots_{0};
    uint32_t confirmed_version_{1};
    uint32_t pending_version_{1};
};

struct RadioBus {
    Si4732Driver si4732{};
    Si5351Driver si5351{};
    Sx1262Driver sx1262{};
    OtaManager ota{};
    bool tx_permitted{true};
    uint32_t uptime_ms{0};
};

class OurApp {
public:
    virtual ~OurApp() = default;
    virtual const char* id() const = 0;
    virtual const char* title() const = 0;
    virtual void on_enter(RadioBus& bus) = 0;
    virtual void on_event(RadioBus& bus, const RadioEvent& event) = 0;
    virtual void on_render(const RadioBus& bus, OurCanvas& canvas) = 0;
};

using AppFactoryFn = OurApp* (*)();

class AppRegistry {
public:
    static AppRegistry& instance() {
        static AppRegistry registry;
        return registry;
    }

    bool register_factory(AppFactoryFn factory) {
        if (factory == nullptr || count_ >= MAX_REGISTERED_APPS) {
            return false;
        }
        for (size_t idx = 0; idx < count_; ++idx) {
            if (factories_[idx] == factory) {
                return true;
            }
        }
        factories_[count_] = factory;
        count_ += 1U;
        return true;
    }

    size_t count() const {
        return count_;
    }

    OurApp* app_at(size_t idx) const {
        if (idx >= count_ || factories_[idx] == nullptr) {
            return nullptr;
        }
        return factories_[idx]();
    }

private:
    std::array<AppFactoryFn, MAX_REGISTERED_APPS> factories_{};
    size_t count_{0};
};

}  // namespace our_fw

#define OUR_FW_CONCAT_INNER(prefix, suffix) prefix##suffix
#define OUR_FW_CONCAT(prefix, suffix) OUR_FW_CONCAT_INNER(prefix, suffix)

#define REGISTER_OUR_APP_IMPL(AppClass, uid) \
    namespace { \
    ::our_fw::OurApp* OUR_FW_CONCAT(our_fw_create_, uid)() { \
        static AppClass instance; \
        return &instance; \
    } \
    struct OUR_FW_CONCAT(OurFwAutoReg_, uid) { \
        OUR_FW_CONCAT(OurFwAutoReg_, uid)() { \
            ::our_fw::AppRegistry::instance().register_factory( \
                &OUR_FW_CONCAT(our_fw_create_, uid)); \
        } \
    }; \
    [[maybe_unused]] const OUR_FW_CONCAT(OurFwAutoReg_, uid) \
        OUR_FW_CONCAT(our_fw_reg_inst_, uid); \
    }

#define REGISTER_OUR_APP(AppClass) REGISTER_OUR_APP_IMPL(AppClass, __COUNTER__)
