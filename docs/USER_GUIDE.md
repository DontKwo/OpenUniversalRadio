# Open Universal Radio User Guide

Open Universal Radio (OUR) runs locally on Windows, macOS, Linux, Raspberry Pi touchscreens, and phone browsers. It starts immediately in **OUR-Sim**, a realistic baseband RF simulator with six synthetic worlds, so you can explore signals, run decoders, verify compliance rules, and learn RF engineering with zero hardware before buying parts.

![Open Universal Radio Desktop Explore Waterfall](../assets/screenshots/01_desktop_explore.png)

---

## Your First 5 Minutes (Zero Hardware Required)

1. **Launch & Verify Health**: Open the downloaded desktop app (see [Desktop Installation Guide](INSTALLATION.md)); your browser opens `http://127.0.0.1:8080` automatically. Click **Self-Test** in the top bar and confirm all diagnostic checks display **PASS**.
2. **Start a Receiver Task**: Click **Listen** (or pick a recommended starter card on the Home screen) and select **Listen to FM Broadcast Radio** (`100.1 MHz` `KOUR Stereo` in the starter `fm_city_broadcast` world).
3. **Explore Live Spectrum & Save IQ**: Switch to **Explore** to view the live spectrum plot and scrolling waterfall. Click any visible peak to tune directly to it, switch color palettes (`Inferno`, `Viridis`, etc.), and click **Save Last 30s IQ** to capture an active signal into your SigMF **Library**.
4. **Practice Transmit Safety Safely**: Open **Transmit**, click the **121.5 MHz** test preset to watch the **ITU RR 2024 Hard Floor** flag `WOULD BLOCK ON ANTENNA` with citation `ITU RR 5.200; Appendix 15`, then switch to **146.520 MHz 2m Simplex**, engage LPF check + Arm toggle + Key, and inject a fault from the **God Mode** drawer to see hardware trip latches in action.
5. **Try Touchscreen & Mobile Skins**: Toggle **Portable Bezel** (`800x480`) or **Mobile 360px** in the top bar to preview field hardware and smartphone interfaces side by side.

---

## Top Safety Strip & Three Device Skins

Every view shares two permanent workspace headers:

1. **Top Safety Strip (`safety.strip`)**: Displays live `RX` / `TX` / `FAULT` status, tuned frequency, active mode, forward power and SWR, Safety Controller interlock state, calculated `FCC OET-65` safe distance, and a prominent **SIMULATION** banner whenever OUR-Sim is active. No theme or Interface Pack can hide or shrink this strip.
2. **Device Skin Switcher (`desktop`, `portable`, `mobile`)**:

![Open Universal Radio 800x480 Portable Bezel](../assets/screenshots/02_portable_bezel_800x480.png)

- **Desktop**: Full workspace with left navigation rail, live top bar, cards, and multi-column calculators.
- **Portable Bezel (`800x480`)**: Hardware field bezel shell (`OUR-Field`) with touch-sized rotary VFO step buttons, guarded ARM cover toggle, PTT switch, and live state LED.
- **Mobile `360px`**: Single-handed bottom navigation dock sized for `360 px` screens with zero horizontal scrolling.

<p align="center">
  <img src="../assets/screenshots/03_transmit_safety_console.png" alt="Transmit Safety Console Hard Floor Check" width="540" />
  <img src="../assets/screenshots/04_mobile_360px.png" alt="Mobile 360px Single-Handed View" width="210" />
</p>

---

## Workspace Navigation & Screen Reference

<details>
<summary>Click to view Screen-by-Screen Reference (All 11 Workspaces)</summary>

### Workspace Reference

- **Home**: Quick launch cards showing honest status chips (`Good` vs `Weak` vs `Needs Filter/Antenna`) based on your active SDR and antenna profiles.
- **Listen**: Beginner goal cards (`FM Broadcast`, `NOAA Weather`, `Aviation AM`, `WWV Time`, `Hydrogen Line`, etc.) displaying matched hardware tips and audio monitor status.
- **Explore**: Live WebSocket FFT spectrum graph + scrolling canvas waterfall, manual frequency input + **Tune**, demodulator selector (`FM`, `NFM`, `AM`, `USB`, `LSB`, `CW`, `APRS`), waterfall palette switcher, and one-tap **Save Last 30s IQ** rewind recorder.
- **Look Up**: Decoded tables for aircraft (`ADS-B 1090 MHz`), ships (`AIS`), weather satellite pass tracks (`NOAA APT`), `APRS` packets, `FT8`, and sub-GHz `433 MHz` telemetry sensors.
- **Transmit**: Exclusive gateway through daemon `TransmitService`. Shows Hard Floor status and exact ITU citation, drive-ladder attenuator plan, matching band LPF verification, safety-of-life typed confirmation prompt, `FCC OET-65` exposure distance, Dummy-Load toggle, Arm + Key + Fault Reset buttons, and live TX Audit Log.
- **Library**: Lists saved `.sigmf-meta` + `.sigmf-data` IQ recordings with sample rate, center frequency, sample count, and timestamps.
- **Maps**: Offline range-ring station radar plotting decoded latitude/longitude contacts relative to your receiver.
- **Engineering** *(hidden in Beginner mode)*: Interactive calculators for **FCC OET-65 RF Exposure**, **Free-Space Link Budget**, **DC Cable Voltage Drop & Battery Runtime / PA Junction Temp**, **Station Digital Twin** SWR health, and virtual sweeps.
- **Learn**: Guided RF exercises with interactive simulated worlds and instant comprehension quizzes.
- **Alerts**: Configure spectral occupancy threshold rules and inspect trigger history.
- **Settings**: Control **Adaptive Complexity** (`Beginner`, `Intermediate`, `Expert`), **Policy Mode** (`Open`, `Strict`, `Classroom`, `Receive-Only`), **6 Interface Packs**, live YAML configuration editor with **Revert to Last Good Config**, **Firmware Dry-Run Flasher**, and the **AI Workbench**.

</details>

<details>
<summary>Click to view God-Mode Simulator Drawer & RF Glossary</summary>

### Simulator & Help Tools

- **Why? Glossary (`topbar.why`)**: Plain-English cards explaining modulation types, SWR, ITU Hard Floor rules, 7-pole low-pass filters, and antenna impedance matching.
- **God-Mode Drawer (`topbar.godmode`)**: Switch simulated worlds (`fm_city_broadcast`, `adsb_airport_approach`, `hf_20m_digital_contest`, `ism_urban_sensors`, `vhf_safety_and_aprs`, `hydrogen_line_zenith`), swap simulated antennas or dummy load state on the fly, and inject realistic hardware faults (`SWR Spike`, `Open Interlock`, `Heartbeat Loss`, `Overtemp`) to observe fault latching and recovery.

</details>

<details>
<summary>Click to view Everyday Troubleshooting</summary>

### Everyday Troubleshooting

| Issue | Quick Fix |
| :--- | :--- |
| Browser shows offline banner (`our-daemon` disconnected) | Check your terminal/tray that `our-daemon` is still running, then click **Retry** |
| **Engineering** tab is missing from sidebar | Switch the top bar **Mode** dropdown from `Beginner` to `Intermediate` or `Expert` |
| **Transmit** rejects keying even in Simulator | Check that the matching band LPF checkbox is confirmed, **Arm** switch is active, and no fault is latched (`Fault Reset`) |
| Want to use a real RTL-SDR or transceiver | Follow [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md) |

</details>

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Desktop Installation Guide](INSTALLATION.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [Customization Guide](CUSTOMIZATION_GUIDE.md)
- [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md)
- [Frequently Asked Questions](FAQ.md)
- [Security Policy](../SECURITY.md)
