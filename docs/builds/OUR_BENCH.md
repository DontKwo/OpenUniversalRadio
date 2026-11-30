# Build Guide: OUR-Bench (Tier 2 Bench TX/RX & Lab Verification)

Build a calibrated laboratory RF workbench for safe full-duplex transmit and harmonic verification for $119 to $469.

![RF Signal Chain](../../assets/diagrams/02_rf_signal_chain_p0_to_p4.png)

---

## At a Glance

| Parameter | Specification |
| :--- | :--- |
| **Tier Name** | OUR-Bench (Kit Class K1-K2, Power Class P0-P1) |
| **Why Pick This One** | Learn hands-on RF transmission safely without radiating over the air. Test your own digital packets, measure harmonic suppression, and verify receiver linearity with calibrated instruments. |
| **Target Budget** | $115.00 - $475.00 (Verified BOM: $118.95 - $468.95) |
| **BOM Source** | [tier2_k2_our_bench.yaml](../../hardware/bom/tier2_k2_our_bench.yaml) |
| **Parts Used** | Transmit exciter (Waveshare SX1262 or ADALM-Pluto), monitor receiver (RTL-SDR V4), 50 dB attenuator ladder, 50-ohm dummy load, band low-pass filter, ferrite chokes |
| **Capabilities** | Full-duplex TX/RX loopback, harmonic suppression audits (2nd and 3rd harmonics >= 45 dBc down), packet decoding, filter insertion loss measurements |
| **Portability** | Benchtop laboratory format (490 g total mass). Powered via USB from host PC (5.2 W continuous) |
| **Assembly Time** | 20 minutes |
| **Soldering Required** | None |
| **Expandability** | 100% reusable. Every component transfers directly into [OUR-Field](OUR_FIELD.md) or acts as the RF calibration station for [OUR-Pro](OUR_PRO.md). |

---

## Bill of Materials

You can build either an economical Sub-GHz packet bench ($119) or a wideband full-duplex transceiver bench ($469):

| Slot | Component Description | Entry Option | Wideband Option | Cost Range (USD) |
| :--- | :--- | :--- | :--- | :--- |
| `tx_exciter` | Transmit RF source | Waveshare Core1262 USB | ADALM-Pluto / Pluto+ SDR | $28.00 - $249.00 |
| `rx_monitor` | Calibrated spectrum receiver | RTL-SDR Blog V4 | Secondary Pluto RX channel | $34.95 - $45.00 |
| `atten_ladder` | 50 dB RF attenuator set | 30 dB + 20 dB SMA 2 W blocks | Mini-Circuits calibrated set | $18.50 - $48.50 |
| `dummy_load` | 50-ohm termination load | 10 W 50-ohm SMA dummy load | 25 W calibrated N-type load | $12.50 - $34.50 |
| `harmonic_lpf`| 7-pole low-pass filter | QRP Labs band LPF kit | Mini-Circuits inline coaxial LPF | $14.50 - $45.00 |
| `coax_leads` | Double-shielded SMA jumpers | 2x 30 cm RG-316 SMA jumpers | Amphenol RG-142 coaxial leads | $6.50 - $18.50 |
| `emi_ferrites` | Clamp ferrites for USB lines | 4x Fair-Rite Mix 31 chokes | Würth Elektronik STAR-TEC | $4.00 - $8.45 |
| **Total** | | **$118.95** | **$468.95** | **$118.95 - $468.95** |

---

## Golden Rule of Bench RF: Receiver Protection

> [!CAUTION]
> **NEVER connect an exciter output directly to an SDR receiver port without at least 40 to 50 dB of attenuation.**
> Even a modest +10 dBm (10 mW) exciter signal will permanently destroy the low-noise amplifier (LNA) front-end of an SDR receiver rated for 0 dBm maximum input.

Always assemble the attenuation ladder before keying the transmitter:

```text
[Exciter TX Out] ---> [7-Pole LPF] ---> [30 dB Atten] ---> [20 dB Atten] ---> [SDR RX In]
                                                                        (Total 50 dB Attenuation)
```

---

## Assembly & Wiring Steps

### 1. Loopback Calibration Chain
1. Connect the SMA male output of your exciter (e.g., ADALM-Pluto TX port or SX1262) to the input of your band-matched 7-pole low-pass filter.
2. Thread the 30 dB RF attenuator onto the filter output.
3. Thread the 20 dB RF attenuator onto the 30 dB block (combining to provide exactly 50 dB of total attenuation).
4. Thread the 30 cm RG-316 coax jumper from the attenuator output into the SMA input of the monitor SDR (RTL-SDR V4 or Pluto RX port).
5. Tighten all SMA connectors finger-tight plus one-eighth turn with an 8 mm wrench.

### 2. Alternate Dummy Load Chain (Single-Ended Transmit)
When testing transmit power without loopback monitoring:
1. Connect `Exciter TX Out` -> `7-Pole LPF` -> `50-Ohm Dummy Load`.
2. Place the monitor SDR with a small whip antenna 1 meter away to sniff stray emissions wirelessly.

### 3. USB and Power Setup
1. Attach two Fair-Rite Mix 31 clamp ferrites onto both the exciter and receiver USB cables.
2. Plug both USB cables into dedicated ports on your computer or a powered USB 3.0 hub.

---

## Verification & Harmonic Audit

1. Launch `OpenUniversalRadio` desktop app.
2. Navigate to **Transmit** view.
3. Check the **Dummy Load Engaged** confirmation box in the software.
4. Set power drive to minimum (-10 dBm or 1 mW).
5. Arm and key the transmitter with a single-tone carrier.
6. Switch to **Explore** view and observe the monitor spectrum:
   - Fundamental frequency appears cleanly at calibrated power level.
   - Second harmonic (2x fundamental) must be at least 45 dB below fundamental peak.
   - Third harmonic (3x fundamental) must be at least 50 dB below fundamental peak.
   - If harmonics exceed -43 dBc, verify the 7-pole low-pass filter orientation.

---

## The Zero-Dead-End Expansion Guarantee

Every item on your bench integrates directly into higher tiers:
1. Migration to [OUR-Field](OUR_FIELD.md): your ADALM-Pluto, HackRF, and RTL-SDR mount directly into the internal SDR bay of the 7-inch portable field radio.
2. Calibration rig for [OUR-Pro](OUR_PRO.md): your 50 dB attenuator ladder, LPF, and dummy load form the mandatory safety verification fixture when commissioning a 100 W power amplifier.
3. No redundant purchases: you already own the exciter and monitor tools required for subsequent engineering work.

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Field Build Guide](OUR_FIELD.md)
- [OUR-Pro Build Guide](OUR_PRO.md)
- [Wiring and Commissioning Guide](../WIRING_AND_COMMISSIONING_GUIDE.md)
- [Regulatory and Safety Guide](../REGULATORY_AND_SAFETY_GUIDE.md)
- [Security Policy](../../SECURITY.md)
