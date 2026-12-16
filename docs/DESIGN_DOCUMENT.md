# Open Universal Radio (OUR): Design Document

> **Status.** This is the original design intent. For what exists today see the status table in the [Project Overview](../README.md).

Prices are US-dollar street prices checked in November 2026; they vary by region and stock. Entries carry sourced datasheets in YAML hardware profiles and must be checked against local distributor listings before purchasing. This is the single source of truth for the project.

---

## 1. Vision and scope

Open Universal Radio (OUR) is an open, infinitely customizable radio platform that runs on a laptop or as a portable device. It receives and transmits on any frequency the attached hardware can reach, at any power the attached amplifier chain can deliver, in any mode software can implement.

- **Two form factors:** laptop and portable. Both can drive external amplifiers of any size, from watts to thousands of watts (section 4.3).
- **Default build:** transmit and receive, Open policy mode.
- **Limits come from the attached hardware and the Hard Floor (section 10.2), and nothing else.** The planner shows hardware limits honestly.
- **Legal awareness, not enforcement,** except the Hard Floor and the optional Strict policy mode.
- **Licence status is not a design input.** No transmit decision depends on a licence class, callsign or licence database.
- **Everything is data and software:** profiles, tasks, scenarios, band plans, themes and layouts are files that AI can regenerate or rewrite at any time.
- **Simulator first:** OUR-Sim runs the whole product with no hardware.
- **Prompt-extensible:** the AI Workbench writes new modes, tasks, interfaces and hardware profiles from plain-language descriptions (section 3.6).

## 2. Principles

1. **Tasks, not frequencies.** Beginner mode offers goals; Expert mode exposes everything.
2. **Everything is data.** New capability should rarely need new core code.
3. **Simulator first.** A feature that cannot run in OUR-Sim or replay from recorded data is not done.
4. **One logical radio** composed from many parts: SDRs, filters, amplifiers, converters, antennas.
5. **The software knows the hardware,** guides the user, and warns before damage.
6. **Transmit and receive are equal citizens.** Both are logged.
7. **Protect equipment and people, inform about law, enforce only the Hard Floor.**
8. **Open and reproducible:** published code, parts lists and build guides.
9. **Honest physics.** No antenna, chip or amplifier is good everywhere, and the interface says so.
10. **Any browser is a screen.**
11. **Prompt-native.** Anything user-visible can be changed by describing the change.
12. **Fail safe.** Loss of host, link or power drops transmit.

## 3. System architecture

### 3.1 Processes

- **radio-core:** hardware abstraction, DSP, modulators, demodulators, decoders, scanner, recorder with a rewindable IQ buffer.
- **planner and task engine:** build the signal chain from profiles and task recipes.
- **transmit service:** the only path to any transmit capability. It applies equipment protection, the Hard Floor, advisory warnings, logging and station ID. Modulators and the T/R sequencer (the transmit engine, section 8.2) run behind it. Interfaces, plugins and remote clients request transmission; they never transmit directly.
- **safety controller:** an independent microcontroller that keys amplifiers and T/R relays (section 4.3).
- **position/time, satellite, battery/thermal services.**
- **access service:** authentication, TLS and per-user permissions for remote clients. Remote transmit also requires the site arm switch (section 4.3).
- **web UI:** served by the daemon; runs full-screen on a device, in a browser on a laptop, or on a phone or tablet.
- **plugin host:** WebAssembly plugins by default; sandboxed Python in Expert mode.
- **AI Workbench:** optional, runs on a laptop (section 3.6).
- **OUR-Sim:** the virtual hardware layer and radio world (section 12).

### 3.2 Technology stack

- **Daemon and DSP core:** Rust, one codebase compiled natively and to WebAssembly. Transforms use an existing FFT crate; SIMD kernels are added where profiling justifies them. One static binary keeps the Pi image small.
- **Scripting:** Python, for Expert-mode scripts and Workbench tooling only.
- **API:** OpenAPI and JSON Schema generate clients and validators.
- **UI:** TypeScript with Svelte; WebGL2 waterfall (WebGPU where available); binary WebSocket frames for spectrum, IQ and audio; Web Audio for sound.
- **Contracts:** JSON Schema and OpenAPI for the API; YAML schemas for profiles, scenarios and configuration. Every module is tested against its contract.
- **Packaging:** native installers for Windows, macOS and Linux; an x86 mini-PC image; a Raspberry Pi image; an installable web app. Docker serves CI and the simulator. Real SDRs on Windows and macOS use the native installer because USB passthrough in Docker Desktop is unreliable.
- **Reference projects:** OpenWebRX+, SDR++, SDRangel, SatDump, GQRX, KiwiSDR, Universal Radio Hacker, GNU Radio, gr-satellites, rpitx, Meshtastic, and HackRF with PortaPack Mayhem firmware.

### 3.3 Hardware abstraction layer (HAL)

One interface, many backends:

- **Soapy:** real SDRs through SoapySDR.
- **Sim:** OUR-Sim.
- **File:** replay of SigMF, WAV and raw IQ.
- **Network:** rtl_tcp, SpyServer, SoapyRemote, KiwiSDR, OpenWebRX and WebSDR receivers.
- **Rig:** Hamlib control of transceivers, antenna tuners and rotators.
- **Serial/LoRa:** SX126x, CC1101 and Si446x-class modules.
- **Bridge:** ESP32 adapters for Wi-Fi and Bluetooth reception (for example drone Remote ID).
- **GPIO-TX:** rpitx-style transmit from a Raspberry Pi 1 to 4 pin. Bench use only, behind a warning. The output is a square wave rich in harmonics and always needs a low-pass filter.
- **Amplifier link:** control and sensing for external amplifiers (section 4.3).

Interface: list devices and capabilities; set center frequency, sample rate, gain, bias tee, antenna port, reference clock source; start and stop receive and transmit streams; T/R switching; telemetry (temperature, overload flag, current draw, forward and reflected power).

### 3.4 Roles

A sensor node (SDR plus a small computer) streams samples; a compute node demodulates and decodes; a display is any browser. They can be one device or several, all through the same API. Chrome-family browsers on desktop and Android can also talk to some SDRs directly over WebUSB with DSP in WebAssembly. Support varies by device; Firefox, Safari and iOS lack WebUSB.

### 3.5 Reuse policy

Wrap proven decoders; write the UI, planner, task engine, transmit service, simulator and glue. Reuse candidates: SatDump, readsb/dump978, rtl_433, direwolf, multimon-ng, AIS-catcher, acarsdec, dumphfdl, radiosonde_auto_rx, DSD-class decoders, WSJT-X libraries, welle.io, slowrx, gr-satellites, Hamlib. OpenWebRX+ is the reference for server mode and SDR++ for plugin interfaces and Android.

Software is MIT License (Copyright (c) 2026 DontKwo) to match repository standards and permit unencumbered plugins; hardware, CAD, schematics, and BOMs are CERN-OHL-S-2.0. External GPL-2.0/MIT decoders run strictly as separate OS subprocesses and are never linked. Vocoder patent status is reviewed per region in third-party documentation.

### 3.6 AI Workbench

A laptop-side application that turns plain language into radio artifacts: decoders, modulators, tasks, hardware profiles, band plans, themes, layouts and complete interfaces.

- **Pipeline:** the AI drafts a contract and tests, writes code or data, runs it in OUR-Sim against a generated scenario, scans permissions, shows a human-readable permissions diff, and installs on approval.
- **Rules:** every RF number must cite a datasheet or measurement; anything touching transmit passes through the transmit service regardless of who wrote it; transmit-related output requires human review.
- **Models:** the user chooses a cloud model or a local model. The radio itself runs no generative AI.

## 4. Hardware

### 4.1 Kits

A kit is a shopping list; the planner works with any subset. Costs are cumulative where a kit says "plus".

| Kit | Contents | Approx. cost | Capability |
| --- | --- | --- | --- |
| K0 Laptop only | Laptop, OUR-Sim, public remote receivers | $0 | Entire software stack, simulated transmit, real signals through public receivers |
| K1 First real receiver | K0 plus RTL-SDR Blog V4 with dipole kit | $45-$100 (about $45-$55 direct from the maker; resellers abroad charge more) | Real HF/VHF/UHF reception from 0.5 MHz, ADS-B, weather satellites, simulator calibration |
| K2 Transmit bench | K1 plus a Pluto-class SDR, a dummy load, 3-30 dB attenuators and low-pass filters for the bands in use | +$250-$400 (Pluto-class); +$20-$60 for LoRa modules only | Low-power transmit into a dummy load; ISM-band packet transmit within regional ISM rules |
| K3 Portable | N100-class mini PC or Pi 4, phone or tablet as screen (or a 7" touchscreen), V4 plus Pluto-class SDR or HackRF Pro, GNSS puck, USB-PD battery, filters, dummy load, antenna set | $550-$1,200 (verified against reference datasheet) | Every K1 and K2 task, portable, at P0-P1 |
| K4 Quality receive | K3 plus Airspy HF+ Discovery, SDRplay RSP1B or RSPdx-R2, filtered LNA, FM notch | +$150-$400 | Higher dynamic range on HF and VHF |
| K5 Rig bridge | Used HF or VHF/UHF transceiver through Hamlib, or a Hermes Lite 2 with its filter board | $100-$900 | Clean real power, 5 W to 100 W |
| K6 Power | External amplifier chains (section 4.3) | +$30 to $4,000+ | 5 W to 1.5 kW and beyond |
| K7 Everything | Multi-SDR rack, KrakenSDR, dishes, converters, GPSDO, rotator | $3,000+ | Direction finding, microwave, astronomy, coherent arrays |

Notes:

- K1 is the purchase at the start of phase 2 (section 14). It supplies real IQ for simulator calibration.
- Transmitting hardware comes from makers or authorized resellers; clone quality varies. Great Scott Gadgets measured one HackRF One clone at up to 22 dB less output than the genuine unit (single sample; verify).
- HackRF One is discontinued. HackRF Pro is its successor: 100 kHz-6 GHz, 8-bit samples, 0.5 ppm TCXO, hardware transmit disable.
- A Pluto-class unit is the practical first transmit chain: full duplex, 12-bit, 325 MHz-3.8 GHz as shipped and about 70 MHz-6 GHz after a reversible firmware unlock. Its stock clock is about +/-25 ppm (verified against reference datasheet), so transmit frequency calibration is mandatory before narrow modes. Verify driver and firmware support per unit.
- An x86 mini PC (N100 class, about $150-$250) outperforms a Pi 5 for multi-SDR work and runs the same code as a laptop. It idles near 6-12 W and reaches 20-25 W under load (verified against reference datasheet). Most run from a 12 V supply, so a USB-PD battery needs a 12 V PD trigger cable. A Pi 4 suits low-cost builds and rpitx experiments; Pi 5 does not support rpitx.
- A phone or tablet as the screen removes the need for a custom enclosure.

### 4.2 Build classes

| Class | Form factor | What it is | Soldering |
| --- | --- | --- | --- |
| 0 Laptop | Laptop | Laptop plus USB SDRs | None |
| 1 Portable (default) | Portable | Mini PC or Pi 4, SDRs, phone or tablet screen, battery | None |
| 2 Tethered | Portable, headless | Box with SDRs in a bag or vehicle; phone or laptop is the screen | None |
| 3 Microcontroller lite | Portable, handheld | ESP32 or Pico, Si4732 broadcast receiver, Si5351 clock generator, LoRa module, small LCD | None to light |
| 4 Power add-on | Either | Any class plus an external amplifier chain | Light to moderate |

Classes 0 to 2 need no soldering. A microcontroller alone never gives "any frequency"; the universal radio needs an SDR. The Si4732 covers AM, FM, shortwave and longwave broadcast only. The Si5351 produces square waves and needs a low-pass filter for any transmit use. All classes share one configuration format and theme system, so layouts degrade gracefully on small screens. Existing open HF transceivers (Hermes Lite 2, Red Pitaya, QRP Labs kits) are supported directly through hardware profiles without building custom RF boards.

### 4.3 Transmit power and external amplifiers

Any class can drive any amplifier. A portable radio is the control head and exciter; the amplifier is a separate unit with its own supply, enclosure and safety loop, connected by coax and a control cable.

**Signal path above P0:** SDR, attenuator, driver, amplifier, per-band low-pass filter, T/R relay, directional coupler (SWR and power sensing), antenna. The coupler sits nearest the antenna so that it measures what the antenna sees. A relay routes the transmitter to a dummy load by default until the first dummy-load check passes. The dummy load is rated for the full output of the class under test and the test duration.

**Drive ladder:** each stage drives the next. An SDR delivers about 10-50 mW; P1 modules lift that to about 5 W; LDMOS boards of 1 kW typically need about 2-20 W of drive; tube-based and legal-limit commercial amplifiers typically need 30-100 W, so a P2 amplifier drives them (verify per product). Required drive, gain and maximum input are profile fields. The planner sets attenuator steps so no stage exceeds its maximum input.

| Class | Output | Typical parts | DC input at full output | Approx. cost | Notes |
| --- | --- | --- | --- | --- | --- |
| P0 | up to ~50 mW | SDR alone | USB | included | Bench and dummy-load work |
| P1 | up to ~5 W | Driver or PA modules per band, low-pass filters, own supply | about 10-15 W | $30-$150 | Cheap modules need measured filtering |
| P2 | up to ~100 W | Tested HF and VHF/UHF amplifiers, 13.8 V supply rated 25-30 A or a LiFePO4 pack, heat sink and fan, low-pass filter set | about 15-22 A at 13.8 V | $150-$700 | N or SO-239 connectors; buy tested units, not bare boards |
| P3 | hundreds of watts to ~1.5 kW | Commercial or proven LDMOS amplifiers, 50 V supply, forced-air cooling, relay-switched filter bank, shielded enclosure | 1 kW out: about 31-40 A at 50 V (1.5-2 kW) | $800-$4,000+ (verified against reference datasheet) | Mains, generator or large battery bank; grounding, ventilation, RF exposure check |
| P4 | above ~1.5 kW | Commercial high-power amplifiers integrated through keying, drive, band-data and interlock interfaces | per amplifier | varies | Interface and protection only; amplifier design is out of scope |

**The amplifier interface (identical for P1 to P4):**

- **RF drive output** at a defined level, with attenuator steps and an optional ALC input.
- **Keying line:** closes to ground or applies a defined voltage and current, per profile, always routed through the safety controller.
- **Band data** to the filter bank and amplifier: 4-bit BCD, analog band voltage, or serial/CAT, per profile.
- **Sense inputs:** forward and reflected power, temperature, supply voltage and current, amplifier fault.
- **Interlock loop:** a series circuit through door, thermal, fault and arm contacts, wired in series with the keying output stage. Opening it drops keying with no firmware involved.
- **Connector:** DE-9 for the local control link; RS-485 or Ethernet for a rack within a site, with its own safety controller in the rack.

**Safety controller (mandatory above P0):** a microcontroller with a hardware watchdog. It keys only while all of these hold: the host heartbeat is alive, the arm switch is on, the interlock loop is closed, the output route (dummy load or antenna) is confirmed by relay sense, SWR is under threshold, temperature and supply are in range, and the time-out timer has not expired. An analog comparator trips on SWR and latches without waiting for firmware; the trip-time target is under 1 ms (verify against each amplifier). The controller starts off at power-up and after any fault, and latched faults need a manual reset. Its logic is a hardware-independent Rust library, tested natively and in OUR-Sim before it runs on a chip.

**Supply and portability math** (efficiency assumptions in the last column; verify with vendor data):

| Output | DC input | Current | Mains input (90% supply) | Battery notes |
| --- | --- | --- | --- | --- |
| 5 W (P1) | 10-15 W | about 1 A at 13.8 V | negligible | A 20,000 mAh USB-PD bank (about 60 Wh usable) runs the exciter plus P1 for hours |
| 100 W (P2), key-down | 200-280 W | 15-22 A at 13.8 V (efficiency 35-50% including the rig) | 220-310 W | A 20 Ah LiFePO4 pack (about 200 Wh usable) gives roughly 1 h key-down; with speech at 15% average duty, several hours |
| 1 kW (P3), key-down | 1.5-2 kW (efficiency 50-65%) | 31-40 A at 50 V | 1.7-2.2 kW: 7-10 A at 230 V, 14-18 A at 120 V | At 12.8 V the same load is 120-160 A, which needs an inverter or a 48 V bank. A 100 Ah 12.8 V LiFePO4 pack (about 1.0 kWh usable, 11-13 kg) gives about 33 min key-down or about 3 h at 15% duty |

Rules that follow:

- Output power never exceeds DC input times the efficiency ceiling. The profile validator rejects vendor claims that break this.
- A 120 V, 15 A circuit supports about 1.4 kW continuous. A 1 kW amplifier needs a 20 A 120 V circuit or 230 V.
- A 16-cell LiFePO4 bank swings about 40-58 V. The amplifier needs a regulated 50 V stage or a profile that accepts that range (verified against reference datasheet).
- Duty cycle is a mode property: SSB speech averages roughly 10-25% of peak power (verified against reference datasheet); FT8, RTTY, FM and AM carrier run at 100%.
- The planner shows supply current, voltage drop, battery runtime, weight, and cable, connector and coax ratings at the operating frequency for every configuration. Cable and connector ratings must exceed peak current with margin.

**Software rules:** each amplifier has a YAML profile (gain, required drive, maximum input, power rating, bands, thermal limit, supply range, efficiency, interface type). The planner computes the drive level for the requested output and refuses what would overdrive or damage the amplifier or exceed its thermal limit. No software cap is tied to any legal limit. The interface shows an RF exposure estimate: power density S = P*G / (4piR^2) with a ground-reflection allowance, compared with the exposure limits of the selected region (verify the factor and limits).

**Build-guide safety:** RF burns and heating, lethal mains and 50 V supplies, fire risk from poor cooling, interference to others, and RF exposure limits. Each amplifier runs from its own supply, never from the compute board. A dummy-load test and a harmonic check come before any antenna connection.

### 4.4 Sourcing rules

- Every slot lists at least two parts, or one part with a standard equivalent, sold by several retailers in several regions.
- A single-source part may fill a slot only if another part fills the same slot. Hermes Lite 2 is sold mainly by one maker; K5 therefore also lists used transceivers through Hamlib.
- No custom boards until the quality-receive and transmit stages are proven; use modules, plug connectors and published wiring diagrams.
- No unverified clone parts for anything that transmits.
- Hardware is described by profile files, so substituting a part means adding a profile, not changing code.
- An outsider tests the build guide.

### 4.5 Practical notes

- Pi 5 limits USB current unless its supply negotiates 5 V / 5 A; many power banks do not. A powered hub serves the SDRs.
- HackRF at 20 Msps is too heavy for a Pi; 8-10 Msps with a waterfall and one demodulator is practical (verified against reference datasheet). Wide spans belong to laptops and x86.
- SMA for receive and low power; N-type or larger beyond a few watts.
- Receiver inputs tolerate little: HackRF -5 dBm, Airspy HF+ +10 dBm. A transmitter output never connects to an SDR input without calibrated attenuation.
- The RTL-SDR Blog V4 bias tee supplies 4.5 V. An LNB needs a 13-18 V injector.
- Filters before an LNA add loss and noise; the planner chooses placement per band.
- Ferrites on USB leads and coax near SDRs; powered USB 3 hubs; bias-tee current budgeted in the planner.
- GNSS-SDR on a Pi is a demonstration at best; run it on a laptop from recorded IQ.
- A Pi Zero 2 W can stream samples but not decode heavily.

## 5. SDR and transmitter options

The software is device-agnostic through SoapySDR and profiles. Figures are approximate.

**What is an SDR?** A software-defined radio performs tuning, filtering, modulation and decoding in software. The hardware is an antenna connector, a tuner chip and fast converters that stream raw samples over USB or Ethernet. One SDR covers a huge range of frequencies and modes by changing software.

| Device | Range | Bandwidth | TX | Approx. price | Role |
| --- | --- | --- | --- | --- | --- |
| RTL-SDR Blog V4 | 0.5 MHz-1.766 GHz (HF through a built-in upconverter) | ~2.4 MHz | No | $35-$55 dongle; kit $45-$100 | Default receiver; 1 ppm TCXO, 4.5 V bias tee |
| Airspy Mini/R2 | ~24 MHz-1.8 GHz (verified against reference datasheet) | 6-10 MHz | No | verify | Better dynamic range than RTL |
| Airspy HF+ Discovery | 0.5 kHz-31 MHz and 60-260 MHz | 0.768 MHz | No | $170-$225 | High dynamic range HF and VHF; longwave |
| SDRplay RSP1B / RSPdx-R2 | 1 kHz-2 GHz | to 10 MHz | No | $130-$160 / $235-$280 | Strong all-round receiver; RSPdx-R2 has three antenna ports |
| HackRF Pro | 100 kHz-6 GHz | 20 MHz | Yes, half-duplex; up to ~15 dBm | $400-$520 | Wide coverage; 8-bit (16-bit at low rates); needs filtering |
| ADALM-Pluto and compatible clones | 325 MHz-3.8 GHz; ~70 MHz-6 GHz after unlock | ~20 MHz; to 56 MHz after unlock | Yes, full-duplex | ~$200-$235 (clones vary; verify) | 12-bit; cheapest full-duplex; some have Ethernet; ~+/-25 ppm clock (verified against reference datasheet) |
| Hermes Lite 2 | 0-38.4 MHz (no 6 m) | 384 kHz per receiver | Yes, 5 W, plus a 17 dBm low-power output | ~$270 plus ~$53 filter board | Open HF transceiver; sold mainly by one maker |
| Red Pitaya STEMlab 125-14 | HF and low VHF (verified against reference datasheet) | verify | Milliwatts (verified against reference datasheet) | verify | HF/VHF transceiver |
| LimeSDR, bladeRF 2.0 micro, USRP B200 class | 100 kHz-3.8 GHz (LimeSDR USB); 47 MHz-6 GHz (bladeRF); 70 MHz-6 GHz (B200) | to ~56-61 MHz | Yes | $400-$1,500+ (verified against reference datasheet) | Higher performance and cost |
| KrakenSDR | 24-1766 MHz, five coherent channels | 2.56 MHz each | No | ~$500 | Direction finding, passive radar |
| SX1262, CC1101, Si4463 modules | Sub-GHz ISM and nearby bands | kHz | Yes, packet; CC1101 ~10 mW, SX1262 up to ~160 mW, Si4463 up to ~100 mW | $5-$25 | Low-cost packet transmit |
| Used transceivers through Hamlib | per rig | per rig | Yes | $100-$900 | Clean real power |

SDR transmitter output is milliwatts with harmonics and spurs; filtering and amplification are part of every serious transmit chain.

## 6. Frequency coverage and add-ons

Every band has a recipe of antenna, filter, amplifier and converter, and the software says what to add instead of refusing.

- Below 500 kHz: the V4 does not reach it. Use an Airspy HF+ Discovery, an SDRplay receiver, or an upconverter.
- HF: V4 with a long wire; better with an Airspy HF+ Discovery.
- Special bands: 978 MHz UAT (United States), 143 MHz GRAVES meteor scatter, 1420 MHz hydrogen line (receive only in practice; it lies inside a Hard Floor band), 161.975/162.025 MHz AIS and 162.4-162.55 MHz weather radio, 400 MHz radiosondes, 433/868/915 MHz ISM, 10.489 GHz QO-100 via LNB.
- Above 6 GHz: LNB or other downconverters for receive and upconverters or transverters for transmit, as profiles.
- Frequency accuracy: calibrate against a signal of known frequency (a broadcast carrier, a digital-TV pilot, a cellular synchronization channel where one exists, or a GNSS-disciplined reference); a TCXO is recommended; a GPS-disciplined clock in K7. The planner shows each device's stated clock accuracy.

## 7. Antenna system

- Starter set: telescopic whip, 1090 MHz ADS-B antenna, V-dipole for 137 MHz, 10-20 m wire with a 9:1 unun, active GNSS patch. Later: discone, QFH, yagi, magnetic loop, dish, transmit-rated antennas, automatic antenna tuner and antenna switch.
- Identification: pick from a picture list or scan a QR code with the device camera or phone.
- The interface scores each antenna against the chosen task (Good / Weak / Won't work), shows which port to use, and explains why on first use. For transmit it reports expected SWR from the antenna profile.
- A signal check compares the measured noise floor and known stations against expectation and suggests a disconnected, wrong or shorted antenna.
- A NanoVNA workflow measures real antennas and feeds profiles.

## 8. Software

### 8.1 Reuse versus own code

| Function | Approach |
| --- | --- |
| SDR drivers | SoapySDR plus vendor drivers |
| Waterfall, demodulation, modulation, recording | Own engine in Rust; SDR++ and OpenWebRX+ as references |
| Weather imagery (LRPT, HRIT, APT) | SatDump |
| Satellite telemetry | gr-satellites |
| ADS-B and UAT | readsb or dump1090, dump978; own map |
| Pagers, packet, AIS, ACARS/VDL2, HFDL | multimon-ng, direwolf, AIS-catcher, acarsdec, dumphfdl |
| ISM sensors | rtl_433 |
| Radiosondes | radiosonde_auto_rx |
| Digital voice | DSD-class decoders; FreeDV and M17 libraries |
| FT8, FT4, WSPR, JS8, Q65, MSK144 and similar | WSJT-X libraries, JS8Call code |
| SSTV | slowrx or similar, plus own encoder |
| FM RDS, DAB+, DRM, DVB-T | built-in RDS; welle.io for DAB+; Dream for DRM |
| LoRa and Meshtastic | vendor firmware and libraries |
| Drone Remote ID | ESP32 Wi-Fi/Bluetooth bridge |
| Orbits and Doppler | SGP4 with TLE or OMM data (offline snapshot plus update) |
| Propagation | VOACAP or ITU-R P.533 for HF; ITM for VHF and above |
| Antenna modeling | NEC engine (nec2c or necpp) |
| Maps | Offline vector or raster tiles (MBTiles) |
| Rig, tuner and rotator control | Hamlib |
| GNSS | GNSS-SDR on recorded files |
| Microcontroller emulation | Renode or Wokwi |

### 8.2 Key subsystems

- **Device manager:** discovers SDRs and front-end boards; presents one logical radio.
- **Profiles (YAML):** antennas, filters, LNAs, converters, amplifiers, SDRs. Fields include frequency range, gain curve, noise figure, P1dB/IP3, loss, power rating, efficiency, clock accuracy, bias requirement, connector type. A validator rejects physically impossible values.
- **Signal-chain planner:** picks path, gain, sample rate, converter offset, drive level and filter; always displays the true frequency.
- **Task engine:** recipes of frequency or search range, demodulator or modulator, decoder, recommended antenna, plain-language explanation and "Why?" text.
- **Transmit engine:** modulators for voice, CW, digital modes, SSTV, packet, data and arbitrary IQ; T/R sequencing; PTT; ID timer. It runs only behind the transmit service.
- **Scanner:** sweeps ranges and logs activity; honest about short bursts it can miss.
- **Recorder and library:** audio, images and IQ in SigMF with metadata.
- **Rewindable IQ recorder:** a rolling buffer of selected spans, with decimated archives for longer history.
- **Automation:** scheduled recordings and transmissions, triggers and alerts.
- **Reference-clock manager:** applies and logs ppm corrections; locks to a GPSDO where present.
- **Position and time service:** hardware GNSS first, simulator or manual fallback.
- **Plugin system:** modulators, decoders, tasks, hardware and interfaces, with declared permissions.
- **Bridges:** a SoapySDR server and a GNU Radio interface so other tools can use OUR's hardware.
- **AI Workbench:** section 3.6.

## 9. Scope

Everything the hardware can do is in scope.

**Receive and decode**

- Broadcast (AM, FM with RDS, DAB+, DRM, DVB-T), shortwave and longwave, aviation (ADS-B, UAT, ACARS, VDL2, HFDL), maritime (AIS, NAVTEX, weather radio with SAME), pagers, ISM and IoT sensors, radiosondes, weather satellites (LRPT, HRIT, APT), L-band satellites with a suitable antenna, SSTV, HF fax and utility stations, FT8, FT4, WSPR, JS8, Q65, MSK144, RTTY, PSK and other digital amateur modes, unencrypted DMR/P25/NXDN/D-STAR/TETRA, LoRa, LoRaWAN and Meshtastic, APRS, time stations, navigation aids, GNSS from recorded IQ, satellite telemetry beacons, amateur satellite transponders, drone Remote ID (through an ESP32 Wi-Fi/Bluetooth adapter), cellular band surveys (passive), wideband spectrum-occupancy studies.
- Radio astronomy: hydrogen line, meteor scatter, solar and Jupiter noise, lightning detection (LF).
- Automatic signal classifier ("looks like...") using classic signal features first, with an offline signal-identification library; an optional small non-generative classifier is the only machine learning on the radio.

**Transmit**

- Voice (FM, AM, SSB), CW, digital amateur modes (FT8, FT4, WSPR, JS8, Q65, MSK144, RTTY, PSK), digital voice (FreeDV, M17), SSTV, APRS, packet and gateway modems such as direwolf, LoRa, arbitrary IQ playback, test tones and sweeps, beacons, satellite uplink with Doppler correction, repeater access with tones, crossband repeater mode on full-duplex hardware, signal generator, user-written modulators through plugins.
- Transmit through the SDR directly, through amplifiers (section 4.3) of any power class, or through existing rigs over Hamlib.

**Analysis**

- Wideband activity heat maps and long-term logs; anomaly alerts.
- RF mapping: GPS-tagged signal strength on foot or by vehicle.
- Direction finding and passive radar with a coherent array.
- Local noise-source monitor and guided interference doctor.
- Spectrum analyzer, scalar network analyzer with tracking generator, modulation analyzer, frequency counter with ppm calibration.
- Emission check: a second SDR behind a calibrated attenuator chain measures the transmitter's harmonics and spurs against the planned mask.

**Engineering tools**

- Link-budget, filter and antenna calculators with printable cut lists; antenna modeling with an open NEC engine; NanoVNA Touchstone import; RF exposure calculator.
- Supply, battery, voltage-drop, cable and duty-cycle calculators for every amplifier class (section 4.3).
- Station digital twin: real antennas, cables, filters and amplifiers entered once; the planner predicts what the station can receive and transmit.
- Logbook with ADIF export; export to SigMF, GeoJSON/KML, CSV, WAV and PNG.

**Experience**

- "What can I hear right now?" tile from location, time, band conditions and an offline shortwave schedule.
- Flowgraph editor with live preview; Python console in Expert mode; HTTP and WebSocket API.
- Server mode: many listeners on one SDR with per-user permissions, as in OpenWebRX; remote operation through the access service.
- Learning mode with guided lessons on simulated or real signals; exam study mode.
- Accessibility: large-text and high-contrast themes, screen-reader support, offline spoken announcements, color-blind-safe palettes, one-handed layouts; externalized strings in many languages.
- Offline first, no telemetry; optional sharing (ADS-B aggregators, signal reports) off by default; Home Assistant and MQTT output.
- Self-test: one tap checks radio, antenna, GNSS, battery, thermals, amplifier chain and transmit path, with plain-language fixes.
- Demo mode: the whole app runs on the simulator.
- Shared gallery of radio recipes; offline voice control through keyword spotting.

**Not shipped as features or presets**

Jamming, navigation-signal spoofing, decrypting encrypted traffic, and replaying access-control or vehicle-remote signals. The platform is general and open, so users can build what they choose with plugins and IQ playback; the project does not ship these as capabilities, and the Hard Floor blocks the protected bands. The simulator can model them for study.

## 10. Transmit design and safeguards

### 10.1 Principle

Transmit is on by default. The transmit service protects equipment and people, informs the operator about the rules where they are, logs everything, and enforces only the Hard Floor. Laws differ by country and band; responsibility for lawful use lies with the operator, and the documentation says so once, plainly. A click-through acknowledgment serves as notice and a record; it does not make an unlawful transmission lawful. Licence status is never an input to a transmit decision.

### 10.2 The Hard Floor

A single sourced data file (`hardfloor.yaml`) that blocks transmit on bands and channels that no authorization for the general public covers in any country. Each entry carries a citation, a last-checked date and any national exceptions as data. Citations refer to the ITU Radio Regulations (RR), 2024 edition; every footnote number and channel width is checked against the current text before release (verified against reference datasheet).

An entry qualifies only if the RR reserve it worldwide for distress and safety, for passive science, or for aeronautical and satellite radionavigation. The check applies to the occupied bandwidth of the planned emission plus the active device profile's local-oscillator leakage and image frequencies, not only the center frequency.

| Entry | Frequencies | Basis |
| --- | --- | --- |
| Aeronautical and survival-craft emergency | 121.5 MHz and 243 MHz, each +/-12.5 kHz | RR 5.200 (121.5 MHz), 5.256 (243 MHz); Appendix 15 |
| Cospas-Sarsat beacons | 406.0-406.1 MHz | RR 5.266, 5.267 |
| Maritime VHF distress and DSC | 156.525 MHz (channel 70) and 156.8 MHz (channel 16), each +/-12.5 kHz | RR 5.226; Article 31; Appendix 18 |
| HF distress and safety | Telephony: 2182, 3023, 4125, 5680, 6215, 8291, 8364, 12290, 16420 kHz. DSC: 2187.5, 4207.5, 6312, 8414.5, 12577, 16804.5 kHz. NBDP: 2174.5, 4177.5, 6268, 8376.5, 12520, 16695 kHz. Each +/-3 kHz | RR 5.108, 5.109, 5.110, 5.111; Appendix 15 |
| Distress satellite bands | 1544-1545 MHz; 1645.5-1646.5 MHz | RR 5.356; 5.375 |
| Exclusive passive bands | 1400-1427 MHz; 2690-2700 MHz; 10.68-10.7 GHz; 15.35-15.4 GHz; 23.6-24.0 GHz; every other band in RR 5.340, imported in full | RR 5.340 (2690-2700 MHz subject to the exceptions in 5.422) |
| Aeronautical radionavigation, VHF and UHF | 74.8-75.2 MHz (marker beacons); 108-117.975 MHz (ILS localizer, VOR, GBAS); 328.6-335.4 MHz (ILS glide path) | RR Article 5 table; 5.180; 5.258 |
| DME, SSR and GNSS lower bands | 960-1240 MHz | RR Article 5 table; 5.328 (960-1215 MHz); 5.328A, 5.329 (1164-1240 MHz) |
| GNSS upper bands | 1559-1610 MHz | RR Article 5 table; 5.328B |
| Radio altimeters | 4200-4400 MHz | RR 5.438 |

Boundaries and exclusions:

- 1240-1300 MHz stays open: it carries a secondary amateur allocation, so a block there would not be always illegal.
- 4990-5000 MHz is not an entry. RR 5.149 urges administrations to protect radio astronomy there but does not prohibit emissions.
- The aeronautical communications band 118-137 MHz, the AIS channels and other safety services are not entries; they get a stronger warning and a typed confirmation (section 10.4).
- No power entry exists. The RR set no universal power limit for the general public, so the power floor is empty. Physical limits (amplifier rating, thermal, SWR, supply) apply, and the operator may set an optional ceiling in Expert settings.
- Noise, sweep and jammer-like waveforms are not a Hard Floor category, because the floor covers frequencies and powers only. Outside a dummy load they require a typed confirmation, and they remain subject to every band entry above.

Dummy-load and simulator use are exempt. Dummy-load mode is a declared, logged state; with an amplifier chain, relay sense and a power check confirm it. In the simulator the Hard Floor evaluates and reports "would block" without stopping simulated transmission, unless the test harness enables enforcement. The file is user-editable in unofficial builds (section 10.6). Every other frequency and power remains open.

### 10.3 Hardware chain

SDR, driver and filter, optional amplifier on its own supply, per-band low-pass filter, T/R relay, directional coupler and SWR/power sensor nearest the antenna, antenna; a dummy load for testing; an arm control and a hardware kill path. The safety controller (section 4.3) keys the amplifier and relay. Spurious output is measured on the reference build before transmit guidance is published. HackRF is half-duplex, so relay and software sequencing matter.

### 10.4 Software behavior

**Equipment protection (on by default):**
- Drive level computed from amplifier profiles; settings that would overdrive or exceed amplifier ratings are refused.
- SWR cutoff, thermal cutoff, supply sensing, automatic fold-back.
- Warning and confirmation when no suitable low-pass filter is selected for the band.

**Human safety:**
- RF exposure estimate and safe distance for the chosen antenna and power.
- Arm control, kill path, always-visible "transmitting" indicator, dead-man timer (requires periodic operator or host activity) and time-out timer (limits continuous key-down; default 3 minutes, adjustable).
- Interlock-loop status.

**Legal awareness (advisory):**
- Regional band-plan data shows what service is on any frequency and what is generally allowed.
- Safety-of-life and sensitive services (aeronautical communications, other maritime VHF, public safety, cellular) show a stronger warning and a typed confirmation, not a block.
- Optional station identifier (callsign or free text): ID timers and log entries. It is a label, never an input to any decision.
- A per-session notice and a log entry per transmission (time, frequency, power, mode, identifier if entered).
- Advisory warnings can be silenced in Expert settings.

**Policy modes:**

| Mode | Behavior |
| --- | --- |
| Open (default) | Protection and advisory warnings; Hard Floor; no other blocks |
| Strict | Band plan enforced; transmit only where the loaded policy allows; settings behind a PIN |
| Classroom | Transmit only inside the simulator |
| Receive-only | Transmit code absent from the image |

### 10.5 Simulated transmit sandbox

The simulator has no real RF output. Any frequency and power can be used inside it with no legal or physical risk. A "SIMULATION" banner is always shown. The transmit service runs in any policy mode in the simulator so every mode can be tested. A real SDR attached to the simulator never receives simulated transmit commands.

### 10.6 Honest limits

- The code is open; anyone can modify it. Official builds are signed; modified builds show "Unofficial build" and log it.
- Protection features can be disabled in Expert settings by an operator who accepts the risk to their hardware; the Hard Floor stays in official builds. Safety-controller functions cannot be disabled from software.
- An SDR connected directly to an antenna bypasses filters and sensors; the documentation says so plainly.
- The Hard Floor covers only transmissions the platform originates. A rig used with its own microphone or key, or a module running its own firmware, is outside it.

### 10.7 Band-plan data

Band plans are YAML files with sources (the United States first), covering service, allocation, typical power limits, mode limits, receive restrictions and warning level. Other regions are contributed as files. The AI Workbench can draft region files from regulator tables; a human checks every citation. These files feed warnings and Strict mode.

## 11. User experience

Home tiles: Listen, Look up, Where am I, Explore, Transmit, Library, Alerts and Automations, Learn, Maps, Settings.

- One-tap **self-test**.
- An **honest status chip** on every task ("Good antenna, strong signal", "No satellite overhead for 40 minutes").
- A **Why? button** on every screen and a glossary overlay.
- **Adaptive complexity:** Beginner, Intermediate and Expert, switchable at any time and per screen.
- **Touch-first, keyboard and knob friendly,** with the same interface on an 800x480 screen, a phone and a laptop.
- An always-visible strip showing RX or TX state, frequency and power.
- One-tap return to the last good configuration.

### 11.1 Custom interfaces and firmware

- **Three levels:** themes (color tokens, fonts, icons, sounds, waterfall palettes), layouts (data describing screens, tiles and widgets), and complete front ends (any web app using the radio API).
- **Default look:** a modern theme. Other looks ship as packs: retro dial, dark tactical, large-print, kid mode, vehicle dash, car-stereo, ham logger.
- **Interface packs:** a folder or zip with a manifest (name, version, author, screen sizes, requested permissions, license), installed from USB, the device's settings page, or a community registry with automated checks and human review.
- **Permissions:** receive control, audio, library, position, scripting, transmit requests. Every transmit request goes through the transmit service. The transmitting indicator is drawn by an overlay that themes cannot hide.
- **AI Workbench** generates packs from prompts, previews them in OUR-Sim and shows a permissions diff.
- **Flashing:** a documented Pi Imager image, user data on a separate partition, A/B boot partitions with automatic rollback (Raspberry Pi tryboot), a recovery mode, UF2 drag-and-drop for Pico firmware, and browser-based flashing over WebSerial for ESP32.

### 11.2 Firmware variants

All variants build from one repository with feature flags.

| Variant | Contents | For |
| --- | --- | --- |
| Full (default) | Receive and transmit, all features, Open mode | Builders and operators |
| Ham | Full, with station ID, logging, band-plan overlays and amateur tasks first | Amateur radio operators |
| Strict | Full, with band-plan enforcement and PIN-locked settings | Clubs, classrooms, shared devices |
| Receive-only | Transmit code absent | Gifts, travel, listening |
| Classroom | Simulator-only transmit, simplified tiles, PIN-locked settings | Teaching |
| Kiosk | One task full-screen | Fixed displays |
| Tethered | No local display; web UI only | Class 2 builds |
| Lite MCU | ESP32 or Pico firmware for broadcast listening and beacons | Class 3 builds |
| Simulator | Laptop and browser build with the virtual radio | Development, demos |

### 11.3 One configuration file, three editors

A single YAML configuration describes build class, firmware variant, region, policy mode, optional station identifier, enabled features and tasks, theme, fonts, colors, language, units, knob and key mappings, start-up task, and the home-screen layout per screen size. A visual configurator, a Settings editor and a prompt box (AI Workbench) all edit the same file.

## 12. OUR-Sim: the simulator

### 12.1 Goal

Run the entire radio (interface, task engine, planner, modulators, decoders, transmit service, recorder, front-end firmware) against a virtual radio world, so the product can be developed, tested, taught and demonstrated before any hardware exists, and any hardware bug can be reproduced as a scenario file. Real decoders run on simulated IQ.

**Size rule:** simulator code and data stay below the product code they test (target: under 40% of repository code). A simulator feature is built only when a product feature or a reproduced bug needs it. Stages C and D are demand-driven.

### 12.2 Staged components

**Stage A (phases 0 to 3):** scenario YAML; emitters (FM, AM, NFM, SSB, CW, ADS-B, weather radio with SAME, pagers, APRS, ISM sensors, FT8, WSPR, AIS, SSTV); noise; channelizer-based mixing; File backend with public IQ; device skin; basic god-mode panel; session record and replay with deterministic seeds. Satellite and digital-voice decoders are tested on recorded IQ through the File backend; SGP4 prediction and Doppler are ordinary software and need no simulation.

**Stage B (phase 4):** virtual hardware impairments (overload, intermodulation, DC spike, image response, ppm drift, AGC, USB drops, phase noise); satellites with Doppler transmitting imagery from source pictures; the virtual transmit ether (amplifier, low-pass filter including missing-filter harmonics, relay, SWR sensor, antenna, propagation to every virtual receiver); virtual test equipment (spectrum analyzer, vector network analyzer, power meter, oscilloscope, frequency counter, dummy load, field-strength meter); fault injection (overload, unplugged antenna, low battery, thermal throttle, GPS loss, amplifier failure, SWR spike, interlock open, heartbeat loss).

**Stage C (phases 5 to 7, on demand):** terrain-aware and ionospheric propagation using existing ITM and VOACAP-class libraries, solar activity, multipath, rain and ducting, meteor scatter and sporadic E, man-made noise models, antenna patterns, multi-station worlds, QSO bots, and the heavier emitters (DAB+, DVB-T, DMR/P25/NXDN/TETRA voice, GNSS constellations, radiosondes, LoRa, radar).

**Stage D (phases 8 to 10, on demand):** microcontroller firmware emulation (Renode or Wokwi), GPU acceleration, antenna mutual coupling, and calibration against measured data.

**Always available:** god-mode panel (drag antennas onto ports, change scenario, time-warp, teleport, change weather and solar conditions, add or remove emitters, inject faults); device skin (800x480 frame with bezel, ports, knob and LED, full-screen, or phone size); virtual peripherals (GNSS module, battery gauge, thermal throttling, camera, knob, speaker, kill switch, touch screen); session record and replay, screenshot capture and fuzzing.

Existing tools are reused wherever they exist: GNU Radio for reference vectors, gr-satellites for satellite IQ, WSJT-X or ft8_lib encoders for FT8 and WSPR, Mode S/ADS-B message encoders from existing libraries with an own modulator (verified against reference datasheet), readsb and dump1090 for decode comparison, SigMF libraries, CelesTrak for orbital elements, NEC2 for antenna patterns, openEMS only for structures NEC cannot model.

### 12.3 Fidelity levels

- **L0 Painted:** fast approximate spectrum for interface prototyping.
- **L1 Baseband-correct:** each emitter is truly modulated, shifted, summed and noised, so real demodulators and decoders work.
- **L2 With impairments:** overload, intermodulation, ADC/DAC effects, phase noise, drift, fading, USB drops.
- **L3 Full RF world:** terrain, ionosphere, multipath, antenna patterns, the whole transmit ether and virtual test equipment.
- **L4 Calibrated twin:** model parameters fitted to measurements and recordings of the owner's own station, with real IQ replayed beside synthetic signals.

All levels share one scenario format. Stage A delivers L0-L1, Stage B L2, Stage C L3, Stage D L4.

### 12.4 Performance

Synthesize each emitter at its own narrow rate and mix into the SDR passband, using a channelizer or FFT-domain synthesis, and synthesize only what falls inside the current passband. A Rust synthesis core with SIMD targets 20 Msps and hundreds of emitters on a laptop (verify by benchmark in phase 0). CPU and memory limits (Docker `--cpus`) give only a rough lower bound for Pi-class performance; final timing runs on real Pi and N100 hardware.

### 12.5 Build order

1. Contracts: HAL, profile, scenario, API, transmit-service rules, Hard Floor schema, configuration schema.
2. HAL with Sim and File backends; an FM station from synthetic IQ into a waterfall and audio (phase 0).
3. Web UI against the API: waterfall, tuning, audio, task launcher, device skin.
4. Planner, profiles and task engine; starter tasks in the simulator.
5. Beginner flows with outside testers using only the simulator (phase 1 exit).
6. An RTL-SDR V4 on the laptop runs the same tasks live; differences become simulator models (phase 2).
7. Stage A emitters in order of difficulty: FM, AM, NFM, ADS-B, weather radio, pagers, APRS, ISM, FT8, AIS, SSTV; satellites and digital voice from recorded IQ (phase 3).
8. Stage B: virtual hardware, impairments, transmit path and ether, test equipment, transmit service and safety-controller logic, with automated tests for every protection, warning, Hard Floor entry and policy mode (phase 4).
9. Packaging: Docker image; scripts building the mini-PC and Pi images; QEMU to check that images boot and install (phase 6).
10. Stage C items as products and bugs require them (phases 5 to 7).
11. Transmit hardware measurements feed Stage D calibration (phases 8 to 10).

### 12.6 Real signals with zero hardware

- Public KiwiSDR, OpenWebRX and WebSDR receivers as a backend (check each operator's terms).
- Public IQ libraries: SigMF community captures, SatDump sample data, decoder test files (verify licenses).
- A live-world scenario generator built from current aircraft positions, CelesTrak satellite elements, regulator broadcast databases and NOAA weather radio stations (check each data source's terms).
- Laptop audio through a virtual audio cable tests FT8, APRS and SSTV decode end to end.

## 13. What can be done with only a laptop

"Written and simulated" and "verified against the real world" are different measures. Verification here means tested against real recordings, real services or real devices available with a laptop alone, plus the item in the last column. Percentages are judgment estimates.

| Area | Written and simulated | Verified in reality | Needs for verification |
| --- | --- | --- | --- |
| Interface, themes, configurator, AI Workbench | ~100% | ~90% (outside testers) | None |
| Task engine, planner, profiles | ~100% | ~70% | Datasheets, real parts |
| DSP, modulation, demodulation | ~95% | ~70% with public IQ | RTL-SDR |
| Decoders | ~90% | ~65% with remote receivers and public IQ | RTL-SDR |
| Satellite prediction, Doppler, imagery | ~90% | ~40% | Antenna and RTL-SDR |
| Position and time | ~95% | ~70% | GNSS puck |
| Transmit software, protection, Hard Floor, policy modes, Hamlib against a dummy rig | ~100% | ~40% (simulated ether; nothing radiated) | Dummy load, spectrum analyzer, a real rig |
| Transmit RF quality: harmonics, SWR, thermals | Models only | 0% | Spectrum analyzer, power meter, dummy load |
| Propagation and RF world | ~90% | ~50% | Real recordings |
| Image build and performance | ~70% | ~50% | The device |
| Phone and tablet interface | ~85% | ~60% | A phone and OTG cable |
| Hardware design: wiring, BOM, firmware | ~70% | ~30% | Assembly and measurement |
| Battery runtime, thermals, USB throughput, audio latency | ~10% | ~10% | Hardware |

**Bottom line:** the unweighted row averages are about 80% written and simulated (excluding the models-only row) and about 50% verified. Weighted by code volume, the share of code and architecture that can be written and simulated is higher, because most code sits in the interface, DSP and decoders. One RTL-SDR V4 kit (about $50) closes most of the receive gap; transmit verification needs measurement equipment, which clubs and makerspaces often lend.

### 13.1 Real-world testing with handheld radios

Handhelds are useful signal sources and receivers.

- **Receive tests:** key a handheld on a simplex frequency (or APRS at 144.390 MHz in North America) to test waterfall, demodulation, squelch and decoders.
- **Protect the SDR:** a 5 W handheld (+37 dBm) close to an unfiltered RTL-SDR overloads it and can damage it. Use low power, several meters of distance, no antenna on the SDR, or a 40-60 dB attenuator chain whose first element is rated for the handheld's power. Never connect a transmitter output straight to an SDR input.
- **Transmit tests:** SDR into a dummy load with a spectrum check first, then low-power over-the-air tests with a handheld as receiver, with station ID where required.
- A NanoVNA provides real antenna, filter and SWR measurements for the simulator's models.

## 14. Development phases

| Phase | Focus | Simulator stage | Exit criteria |
| --- | --- | --- | --- |
| 0 | Contracts, repository, simulator skeleton | A | FM station visible and audible in the browser from synthetic IQ |
| 1 | Interface, task engine, planner, device skin | A | An outside tester completes five tasks in the simulator unassisted |
| 2 | First real receiver (RTL-SDR V4 on the laptop) | A | Same tasks work on live signals; simulator updated with differences |
| 3 | Emitters, decoders, satellites, ADS-B, digital voice | A | All starter tasks pass on simulated and recorded IQ |
| 4 | Virtual hardware, transmit ether, Hard Floor, safety-controller logic | B | Protections and policy modes pass automated tests; faults produce helpful messages |
| 5 | AI Workbench | C as needed | A new decoder built from a prompt passes its tests in the simulator |
| 6 | Portable build: mini-PC and Pi images, power, thermals, tethered mode | C as needed | Receive runtime of at least 4 h from a 20,000 mAh USB-PD battery (target); a beginner completes a task on the device |
| 7 | Quality receive tier | C as needed | Measured improvement over the base receiver |
| 8 | Transmit hardware: Pluto-class, LoRa, dummy-load tests, safety-controller prototype | D | Spurious output measured; SWR cutoff and kill path verified |
| 9 | Rig bridge, HF transceivers, external amplifier classes P1 to P4 | D | Amplifier interface, interlock loop and safety controller verified at each class |
| 10 | Custom front-end boards, multi-SDR, direction finding, converters | D | Planner drives them; measured improvements |
| 11 | Documentation, legal review, independent reproduction, release | all | An outsider builds it from the guide |

Phases 0 to 5 need no hardware beyond the laptop, apart from the single receiver in phase 2.

## 15. Testing and validation

- Decoder tests from simulated and recorded IQ on every change, with golden vectors from reference tools.
- Transmit-service tests for every protection, Hard Floor entry, warning, confirmation, policy mode and logging case.
- Hard Floor citations rechecked against the current Radio Regulations before every release; every "verify" item in this document cleared or documented.
- Safety-controller tests covering heartbeat loss, interlock opening, SWR, thermal, supply and time-out faults, including a halted-firmware test that proves the interlock drops keying alone.
- Simulator regression with replayed sessions and screenshot comparison.
- AI-generated artifacts tested against their contract and a simulator scenario at install time.
- Usability tests with 10-20 non-radio users.
- RF measurements of filters, harmonics and calibration before any transmit guidance is published.
- Battery and thermal tests at full load; reproduction of the build by an outsider.

## 16. Risks

| Risk | Mitigation |
| --- | --- |
| Scope explosion | Staged simulator, phase gates; everything is a plugin, profile or task |
| Simulator drifts from reality | Replay real recordings; early cheap receiver; every real-world surprise becomes a model; calibration |
| Simulator larger than the product | Size rule (section 12.1); stage gating; reuse existing tools; scenarios and models are data |
| AI-generated code quality | Contracts and tests first; small modules; second-AI review; prompts and specs kept in the repository |
| AI-generated plugins misbehave | Sandbox, permissions diff, simulator-first install; transmit always through the transmit service |
| Harm from transmit | Hard Floor, safety controller, protection chain, logging, Strict mode |
| High-power hazards (voltage, fire, RF exposure) | Interlock loop, exposure display, tested amplifiers only, build-guide safety sections |
| Remote access abuse | Authentication, TLS, per-user permissions, site arm switch for remote transmit |
| Legal exposure for authors and sellers | Operator-responsibility documentation; legal review before release; equipment-marketing review |
| Parts discontinued, single-source or clone quality | Profile-based hardware; alternates per slot |
| Overload and poor reception | Filters, bias-tee management, AGC; planner warnings |
| License conflicts | MIT software, CERN-OHL-S-2.0 hardware; license check per reused project; GPL-2.0-only tools as separate processes |
| Rules vary by country | Region data files and advisory screens |

## 17. Decisions and open design questions

### Decided

- Two form factors: laptop and portable. Both can drive external amplifiers of any power class.
- Default build transmits and receives in Open policy mode.
- The Hard Floor (section 10.2) is the only default block; everything else is advisory. It contains no power entry and no waveform category.
- Licence status is not a design input.
- Power classes P0 through P4, with an identical amplifier interface from P1 up; DE-9 for the local control link.
- The safety controller is mandatory above P0, with an interlock path that works without firmware.
- Rust daemon and DSP core; Python for scripting; TypeScript with Svelte for the interface.
- Kits K0 to K7; a laptop or mini PC with a phone or tablet screen is the default hardware.
- AI Workbench is in scope and runs off the radio; the radio has no generative AI.
- Simulator targets staged fidelity from L0 to L4 under the size rule.
- First transmit modes: CW, FM voice, FT8 and FT4, WSPR; then SSB, SSTV, packet and IQ playback.
- First band plan: the United States; other regions as data files.
- Licensing: MIT software, CERN-OHL-S-2.0 hardware.
- Off-the-shelf modules first; custom boards after transmit and quality receive are proven.

### Open design questions

- How are band-plan warning texts written, reviewed and kept current by region?
- Which amplifier modules form the tested reference set for P1 to P3, and which commercial amplifiers for P4?
- What is the interface-pack manifest and permission format, and who reviews registry submissions?
- Which microcontroller-lite features suit each chip (ESP32, Pico, Teensy)?
- Which public receiver networks permit programmatic use?
- How are third-party sales and kits handled under equipment-marketing rules?
- Which national exceptions to Hard Floor entries (for example RR 5.422) ship as data in the first release?

## 18. Prompt playbook for AI-written software

- Give the AI one component at a time, with the contract it must satisfy and the tests it must pass.
- Ask for tests before code, then code, then a self-review against the contract.
- Generate test vectors from reference tools first; every decoder and modulator passes them before integration.
- Keep this document in the repository as the source of truth and ask the AI to update it when decisions change.
- Pin library versions and generate a reproducible environment from day one.
- Reproduce every bug as a simulator scenario file, then fix it.
- Never let the AI invent RF specifications; every number in a profile needs a datasheet or measurement source.
- Treat all transmit, safety-controller and Hard Floor code as needing human review plus an independent AI review.
- Use the AI Workbench to generate profiles, tasks, interface packs and region files once it exists.

## 19. Next steps

1. Create the repository and development environment; generate the contracts from sections 3, 4.3, 10, 11 and 12.
2. Build phase 0: a synthetic FM station in the browser in the device skin, and benchmark the synthesis core.
3. Build the transmit service, Hard Floor and safety-controller logic with tests before any real transmit path.
4. Build the configuration schema, configurator, Settings editor and prompt editing early so every feature is toggleable.
5. Write the first ten task recipes and hardware profiles in YAML.
6. Write `hardfloor.yaml` with a citation for every entry, and the United States band plan with warning texts and sources.
7. Buy an RTL-SDR Blog V4 kit when phase 1 exits.
8. Draft the AI Workbench pipeline: prompt, contract, code, simulator test, permissions diff.
9. Publish the bill of materials with alternates after phase 3.
10. Obtain a legal review of equipment, marketing and liability questions before public release.
## 20. Mechanical CAD, Wiring, and Firmware SDK Architecture

### 20.1 Standardized Hardware Configurations and Modular Accessories
- Five mechanical tiers span bench to 19-inch rackmount: `OUR-Nano` (K1/K2 desktop sled), `OUR-Pocket` (Class 3 handheld), `OUR-Field` (K3 7-inch portable), `OUR-Pro` (K4/K5 100 W go-box), and `OUR-Apex` (K6/K7 19-inch 3U base rack).
- All single-piece 3D-printed sub-parts fit within a 220 x 220 x 220 mm print volume, use >= 2.4 mm walls, M3 brass heat-set insert bosses, and 0.25 mm sliding clearances for snap-in accessories.
- Eight modular printable accessories share common mounting rails, 1/4-20 tripod bosses, and the universal DE-9 / Anderson Powerpole wiring harness: standalone Safety Controller box, 6-band LPF enclosure, SWR directional coupler housing, 137 MHz V-dipole mast hub, magnetic loop stepper bracket, phone/tablet gimbal, USB-PD dovetail battery sled, and 100 W dummy load thermal shroud.

### 20.2 Reflashable Firmware Framework
- **Host / SBC (`our-daemon`)**: Single Cargo workspace builds all variants (`full`, `ham`, `strict`, `receive-only`, `classroom`, `kiosk`, `tethered`, `simulator`) with A/B `tryboot` partition rollback on Raspberry Pi 4 and verified manifest updates.
- **Safety Controller (`firmware/safety-controller`)**: Rust `#![no_std]` crate built on `our-safety` with customizable `SafetyHook` callbacks, TPS3823 hardware watchdog, and LM393/CD4013 sub-1 ms analog SWR trip latch.
- **Class 3 Handheld (`firmware/lite-mcu`)**: C++20 `OurAppFramework` supporting `REGISTER_OUR_APP(Class)` single-macro app authoring, ESP32-S3 dual OTA A/B rollback partitions, RP2040 `.uf2` drag-and-drop flashing, and native PC simulator verification.

## Related Documentation

- [Project Overview](../README.md)
- [Agent Workforce Plan](AGENT_WORKFORCE_PLAN.md)
- [System Architecture](ARCHITECTURE.md)
- [BOM and Budgets](BOM_AND_BUDGETS.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md)
