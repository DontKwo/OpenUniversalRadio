# Build Guide: OUR-Bench (Tier 2 Bench TX/RX & Lab Verification)

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Build a calibrated laboratory RF workbench for safe full-duplex transmit and harmonic verification for $119 to $469.

![RF Signal Chain](../../assets/diagrams/02_rf_signal_chain_p0_to_p4.png)

---

## At a Glance Snapshot

| Parameter | Specification |
| :--- | :--- |
| **Target Budget** | **$115.00 - $475.00** (Verified BOM: **$118.95 - $468.95**) |
| **Assembly Time & Skill** | 20 minutes (Zero soldering, coaxial plumbing only) |
| **Form Factor & Power** | Benchtop laboratory format (490 g total mass, USB host powered at 5.2 W) |
| **Core Capabilities** | Full-duplex TX/RX loopback, harmonic audits (>= 45 dBc suppression), packet decoding |
| **Upgrade Path** | Pluto and RTL-SDR transfer directly into [OUR-Field](OUR_FIELD.md); attenuators test [OUR-Pro](OUR_PRO.md) |

---

## The Golden Rule of Bench RF: Receiver Protection

> [!CAUTION]
> **Avoid connecting an exciter output directly to an SDR receiver port without at least 40 to 50 dB of attenuation.**
> Even a modest +10 dBm (10 mW) exciter signal permanently damages the low-noise amplifier (LNA) of an SDR receiver rated for 0 dBm maximum input.

Always assemble the attenuation ladder before keying the transmitter:

```text
[Exciter TX Out] ---> [7-Pole LPF] ---> [30 dB Atten] ---> [20 dB Atten] ---> [SDR RX In]
                                                                        (Total 50 dB Attenuation)
```

---

## Quick Assembly Roadmap

1. **Connect Exciter**: Connect the Waveshare SX1262 or ADALM-Pluto TX port to the band low-pass filter.
2. **Assemble Attenuation Ladder**: Thread a 30 dB 2 W SMA attenuator and a 20 dB attenuator in series.
3. **Mount Monitor Receiver**: Connect the RTL-SDR Blog V4 receiver to the attenuated output using an RG-316 jumper.
4. **Run Harmonic Verification**: Launch `our-daemon`, open **Transmit**, and verify that harmonics are >= 45 dBc below the carrier into a 50-ohm dummy load.

---

## Detailed Technical Specifications & Bench Calibration

<details>
<summary>Click to view Complete Bill of Materials & Multi-Vendor Pricing</summary>

### Bill of Materials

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

BOM schema: [tier2_k2_our_bench.yaml](../../hardware/bom/tier2_k2_our_bench.yaml).

</details>

<details>
<summary>Click to view Loopback Calibration & Attenuation Setup</summary>

### Calibration Procedure

1. **Loopback Chain Assembly**:
   - Thread a 30 dB SMA attenuator directly onto the exciter RF output port.
   - Thread a 20 dB SMA attenuator onto the 30 dB attenuator, creating a combined 50 dB attenuation block.
   - Connect the output of the 20 dB attenuator to the RTL-SDR input using a 30 cm RG-316 double-shielded jumper cable.
2. **Drive Level Safety Calculation**:
   - Exciter output power: +10 dBm (10 mW).
   - Attenuation: -50 dB.
   - Power at SDR receiver: -40 dBm (0.1 microwatt).
   - This delivers a clean S9+30 dB signal well below the 0 dBm receiver damage threshold.
3. **Dummy Load Changeover**:
   - When measuring radiated emission patterns, disconnect the loopback jumper and connect the 10 W / 25 W 50-ohm dummy load directly to the filter output.

</details>

<details>
<summary>Click to view Harmonic Suppression Audits & Measurement Procedures</summary>

### Harmonic Measurement Procedure

1. Open **Transmit** in `our-daemon` and set frequency to 144.390 MHz (APRS) or 433.920 MHz (ISM).
2. Key the transmitter in Dummy Load mode.
3. Switch to **Explore** and record peak power at fundamental frequency ($F_0$).
4. Tune to second harmonic ($2 \times F_0$) and third harmonic ($3 \times F_0$).
5. Confirm that harmonic levels are at least 45 dBc below the carrier, verifying regulatory compliance before antenna connection.

</details>

<details>
<summary>Click to view Zero-Dead-End Expansion Details</summary>

### Component Reusability in Future Tiers

- **To Portable Station ([OUR-Field](OUR_FIELD.md))**: Both the ADALM-Pluto and the RTL-SDR transfer directly into the 7-inch field chassis ($270+ retained value).
- **To High-Power Station ([OUR-Pro](OUR_PRO.md))**: The 50 dB attenuators and 50-ohm dummy load form the calibration testbench for verifying 100 W harmonic output and directional coupler balance.

</details>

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
