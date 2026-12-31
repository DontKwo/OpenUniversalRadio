#pragma once

#include <array> // noqa: 17
#include <cstddef>
#include <cstdint>

namespace our_fw::hal {

struct BoardPinMap {
    uint8_t i2c_sda_gpio;
    uint8_t i2c_scl_gpio;
    uint8_t spi_sck_gpio;
    uint8_t spi_mosi_gpio;
    uint8_t spi_miso_gpio;
    uint8_t sx1262_cs_gpio;
    uint8_t sx1262_dio1_gpio;
    uint8_t lpf_sel_0_gpio;
    uint8_t lpf_sel_1_gpio;
    uint8_t ptt_in_gpio;
    uint8_t tx_kill_sense_gpio;
    uint8_t vbat_adc_gpio;
    uint8_t audio_dac_gpio;
    uint8_t encoder_a_gpio;
    uint8_t encoder_b_gpio;
    uint8_t encoder_btn_gpio;

    static constexpr size_t PIN_COUNT = 16U;

    constexpr std::array<uint8_t, PIN_COUNT> all_pins() const {
        return {
            i2c_sda_gpio,
            i2c_scl_gpio,
            spi_sck_gpio,
            spi_mosi_gpio,
            spi_miso_gpio,
            sx1262_cs_gpio,
            sx1262_dio1_gpio,
            lpf_sel_0_gpio,
            lpf_sel_1_gpio,
            ptt_in_gpio,
            tx_kill_sense_gpio,
            vbat_adc_gpio,
            audio_dac_gpio,
            encoder_a_gpio,
            encoder_b_gpio,
            encoder_btn_gpio,
        };
    }
};

// Matches schematic OUR-SCH-006 (06_lite_mcu_pocket_wiring.yaml): avoids PSRAM (35-37) and USB (19-20).
constexpr BoardPinMap ESP32S3_PINS{
    8, 9, 10, 11, 12, 13, 14, 6, 7, 17, 18, 4, 21, 1, 2, 3,
};
constexpr uint8_t ESP32S3_SI4732_RST_GPIO = 45;
constexpr uint8_t ESP32S3_SX1262_BUSY_GPIO = 46;
constexpr uint8_t ESP32S3_SX1262_RST_GPIO = 47;
constexpr uint8_t ESP32S3_TFT_SCK_GPIO = 38;
constexpr uint8_t ESP32S3_TFT_MOSI_GPIO = 39;
constexpr uint8_t ESP32S3_TFT_CS_GPIO = 40;
constexpr uint8_t ESP32S3_TFT_DC_GPIO = 41;
constexpr uint8_t ESP32S3_TFT_RST_GPIO = 42;
constexpr uint8_t ESP32S3_TFT_BL_GPIO = 48;

// Unique RP2040 GPIOs (<= 28) matching non-conflicting Pico peripherals.
constexpr BoardPinMap RP2040_PINS{
    4, 5, 18, 19, 16, 17, 20, 6, 7, 8, 12, 26, 13, 9, 10, 11,
};

#if defined(BOARD_ESP32S3)
constexpr BoardPinMap ACTIVE_PINS = ESP32S3_PINS;
constexpr const char* ACTIVE_BOARD_NAME = "esp32s3";
#elif defined(BOARD_RP2040)
constexpr BoardPinMap ACTIVE_PINS = RP2040_PINS;
constexpr const char* ACTIVE_BOARD_NAME = "rp2040";
#else
constexpr BoardPinMap ACTIVE_PINS = RP2040_PINS;
constexpr const char* ACTIVE_BOARD_NAME = "host_sim";
#endif

}  // namespace our_fw::hal
