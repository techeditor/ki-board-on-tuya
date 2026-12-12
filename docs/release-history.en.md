# Release history (hardware / firmware / Companion)

[中文](release-history.md)

This page lists how the Ki-board hardware, firmware and Companion versions changed, newest first.

- **Project line `v0.x`**: v0.1 is the external ESP32 reference design, v0.2 is the first in-house design on the Tuya T5AI-Core, v0.3 is the current iteration (a refactor).
- **Subsystem versions `v0.x.y`**: hardware, firmware and Companion are numbered separately under the project line. For one working keyboard the `x` matches across the three; each `y` counts up on its own.
- **Hardware `y`** is a board revision (v0.3.0, v0.3.1, v0.3.2, v0.3.3). **Firmware and Companion `y`** goes up by 1 in every commit that changes implementation files, so the numbers are dense. This page lists only meaningful points: GitHub releases, user-visible features and hardware revisions.
- Dates come from commit history and export file names. Where only the month is certain, only the month is given. **Verified on a real board** means it ran on hardware; **not on a real board** or **no real-board record** means there is no such record.

Current: hardware v0.3.3 standard, firmware 0.3.119, Companion 0.3.39 (latest GitHub release v0.3.119).

---

## 2026-12-03

- **Release**: v0.3.119 (GitHub), firmware 0.3.119 and Companion 0.3.39. It includes the user-visible changes below from firmware 0.3.113–0.3.119 and Companion 0.3.28–0.3.39.
- **Firmware**: the LCD font gains 29 common chat characters, and the 16 px glyph for 咯.
- **Firmware**: Chat reply text shows before and while it is spoken.
- **Firmware**: the keyboard screen no longer shows "ready" repeatedly.
- **Firmware**: the header USB / Bluetooth icons follow the real link state. After USB frames stop for more than 7 seconds and then resume, the USB link is restored.
- **Firmware + Companion**: the firmware reports where the effective PID comes from, and the Companion shows it.
- **Companion**: clearer Bluetooth pairing hints, the "not paired" error is translated, and device credential status is shown as plain text.
- **Companion 0.3.36**: backend errors are sent as error codes and translated in the UI (Chinese and English).
- **Companion 0.3.37**: fixes direct Bluetooth pairing writes failing on Windows (error 0x80070057): writes are split into 20-byte chunks at the default MTU.
- **Firmware + Companion 0.3.38**: reply options are shown as wide as the row at 12 / 14 / 16 px (the Companion label cap goes from 24 to 64 bytes, and the firmware cuts at the real pixel width and adds "..." only when a label does not fit).
- **Companion 0.3.39**: fast knob turns are merged into one net move, and Kiro Crew is not focused again when it is already in front, so browsing prompt history no longer lags.
- **Firmware 0.3.119**: in keyboard input mode, when the input bar has text the knob moves a caret inside it (one character per detent, stops at both ends, no knob event goes to the computer). Newly recognized text is inserted at the caret. K4 single press deletes the character before the caret; K4 long press still clears. The empty bar and PC-fill mode are unchanged.
- **Companion: macOS support (experimental)**: it builds and launches, and includes the Accessibility permission row, Kiro Crew gateway identity checks and key injection into Kiro Crew. The macOS build and launch (M0) and the macOS gateway identity check (`crew_identity`) were contributed by Ter Jing Ng (https://github.com/terjing). **It has not been verified on a real Mac yet**; treat it as a preview.
- **Docs**: new release history page; user manual and protocol docs updated.

## 2026-11-28

- **Hardware v0.3.3 standard**: compared with v0.3.2, the level shifter SN74LV1T34DBVR and its related resistors and capacitors are removed. On the T5AI-Core side the nets `WS_DIN_3V3` and `WS_DIN_5V` are shorted, so the 3.3 V GPIO drives the WS2812 chain directly. Everything else is unchanged, including the pins. "Standard" means normal-height key switches (v0.3.1 is low-profile). Status: **verified on a real board** (the LED chain works in testing).

## 2026-11-25

- **Release**: v0.3.112 (GitHub), firmware 0.3.112 and Companion 0.3.27.
- **Companion 0.3.27**: the interface themes are named "Ki-board Dark" and "Ki-board Light" (a saved theme choice keeps working).
- **Companion / docs**: the main path to Kiro Crew is the **local API** (REST and WebSocket on the loopback address, with the gateway identity checked first). Hooks and key injection are the fallback. See the [protocol](../shared/protocol/protocol.md).
- **Docs**: a [user manual](user-manual.en.md) ([中文](user-manual.md)) covers keys, lights, menus, pairing, Wi-Fi and FAQ.

## 2026-11-23

- **Firmware 0.3.103**: the status bar shows "Connecting Wi-Fi..." while the keyboard joins or rejoins a network.

## 2026-11-21

Versions at the end of the day: firmware 0.3.102, Companion 0.3.22.

- **Firmware + Companion: Bluetooth pairing.** The Companion pairs with the keyboard over Bluetooth with no USB cable, and the pairing is confirmed on the keyboard. The keyboard advertises as `Ki-board-XXXXXX` and the Companion finds it by that name. The pairing window cannot be used up, and pairing completes only after the key is stored.
- **Firmware + Companion: scenes.** The keyboard switches between application scenes. The Companion has a scene page with import, export and sync to the keyboard. K1–K3 fire on release of a single click; a 500 ms long press switches the instance.
- **Firmware + Companion: input bar.** The home page gets a voice input bar with two input modes. Without the Tuya cloud, the voice key falls back to speech input on the PC. K1–K3 keep their meaning while the bar is open.
- **Firmware**: Settings gets "Device info" (read-only; shows Tuya PID / UUID / AuthKey status) and "Reset system" (two confirmations; clears settings, Wi-Fi, Tuya activation and pairings). The Wi-Fi help page says the keyboard rejoins networks it has used, and the saved-network limit goes from 10 to 8. The boot splash stays 4 s and any key skips it.
- **Firmware**: only two build profiles remain, release and debug.
- **Companion**: interface revision 8 (clearer layers, one-click theme and language switch, device and advanced views, live key display), a Device info block, and a notice when the keyboard does not answer.

## 2026-11-19

Versions at the end of the day: firmware 0.3.85, Companion 0.3.11.

- **Companion**: the interface shows the Companion version.
- **Docs**: the hardware docs state that the LED chain power switch applies to v0.3.2 and later.

## 2026-11-18

Versions at the end of the day: firmware 0.3.84, Companion 0.3.9.

- **Companion**: the new interface shell becomes the default entry. The Connection view is regrouped, auto-connect backs off between tries, and the last link choice is remembered. The gateway bundled with the Kiro Crew desktop app is accepted.
- **Firmware**: LCD rounded frames and centred text, with one style at 12 / 14 / 16 px.

## 2026-11-17

Versions at the end of the day: firmware 0.3.80, Companion 0.3.7.

- **Release**: v0.3.63 and v0.3.74 (GitHub). v0.3.63 is firmware 0.3.63 with Companion 0.3.4, v0.3.74 is firmware 0.3.74 with Companion 0.3.4. These are the first two GitHub releases.
- **Firmware + Companion: Wi-Fi.** The keyboard remembers Wi-Fi networks it has used and rejoins them (up to 10 at the time). "Change Wi-Fi" is separate from "Unbind device". Holding K1 + K6 for 5 s opens the unbind and re-pair confirmation.
- **Firmware + Companion: fonts.** All LCD text uses Unifont 16 px, then a 14 px pixel font, Ki-board Pixel 14, is added, and Settings offers 12 / 14 / 16 px.
- **Firmware + Companion: interface language.** All LCD text goes through a string table, the interface language is a setting, and a Chinese font is added.
- **Firmware**: unified LCD menus and a keyboard work state machine; battery gauge sampling, hysteresis and charge detection fixes; long text scrolls with the knob; a chat status animation with partial refresh; a Kiro Crew session can be bound from Settings. A custom boot splash and local firmware update (OTA) exist in the firmware and the Companion and are **not open yet** (OTA only accepts an officially signed package).
- **Companion**: streaming speech recognition on the PC (see [pc-asr.md](pc-asr.md)); every keyboard setting can be changed from the Companion; the Kiro Crew gateway identity is checked before the local secret is sent; the Tuya product ID can be written over USB at run time.
- **Docs**: public docs brought up to v0.3, with a new [architecture overview](architecture.md).

## 2026-11-16

Versions at the end of the day: firmware 0.3.53, Companion 0.3.2. **The v0.3 refactor is merged into main.**

- **Firmware**: migrated to the v0.3 hardware (6 keys K1–K6, EC11 encoder, 7 WS2812, 12P LCD). **0.3.19 is the first firmware version number for v0.3 hardware.** The v0.2 firmware is archived and tagged `v0.2-final` (archived version 0.2.17).
- **Firmware**: single / double / long press gestures and key mapping; actions bound per gesture; LED setting Off / On / Auto with auto power-off; a hardware test page (Settings > Test hardware); battery level in the header; new LCD menus and key lights.
- **Firmware + Companion: Bluetooth secure channel** (firmware 0.3.50, Companion 0.3.2).
- **Companion 0.3.0 / 0.3.1**: version aligned to v0.3; interface redesign with a key map panel for per-gesture actions; stability and security hardening of the Crew API.
- **Firmware support for hardware v0.3.2**: the LED chain power switch (P18 = `LED_PWR_EN`), with a `led_power` bring-up program for checking it.
- **Hardware**: the [v0.3.1 low-profile pin and netlist notes](../hardware/pinmap/netlist-v0.3.1-low-profile.md) and the export files are added; every v0.2 pin-map file gets a version suffix.
- **Status**: the v0.3.0 bring-up programs (keys, encoder, lights, LCD self-test) are **verified on a real board**.

## 2026-11-05

- **Hardware v0.3.1 low-profile**: BOM, schematic PDF, PCB PDF and pick-and-place files exported (file names carry `v0.3.1_low-profile_2026-11-05`). The electrical design and GPIO assignment match v0.3.0. It uses low-profile hot-swap sockets, and the LEDs are WS2812B-MINI-V3J, mounted reversed to shine through a slot. The PCB silkscreen date is 2026-10-26. Status: **no real-board record**.

## 2026-11 (exact day unknown)

- **Hardware v0.3.2 standard**: v0.3.0 plus a WS2812 chain power switch. P18 drives a high-side P-MOS that cuts the chain supply when the lights are off, so the idle current drops to about zero. See [pinmap-v0.3.md](../hardware/pinmap/pinmap-v0.3.md), section 5. Status: **no real-board record** (firmware support and the bring-up program were merged on 2026-11-16).

## 2026-10

- **2026-10-12 Companion**: the branch with the Kiro Crew local API is merged into main.
- **2026-10-02 Hardware v0.3.0**: the v0.3 expansion board design is added: 6 hot-swap key sockets, an EC11 encoder, 7 WS2812, a 12P LCD (ST7789P3), and no expansion-board USB, power or battery circuit. PCB silkscreen `v0.3.0, 2026/10/2`. The schematic review, PCB and strict EDA DRC (0 errors) were done on 2026-10-01; the export is `SCH_Expansion Board_v0.3_lite_2026-10-01.pdf`. See [README-v0.3.md](../hardware/pinmap/README-v0.3.md) for pins and netlist.

## 2026-09

- **2026-09-30 Project**: the unified version scheme is set.
- **2026-09-17 Companion**: single-source version management is added.
- **2026-09-15 Firmware 0.1.8 / 0.1.12 (v0.2 hardware)**: release builds locked; the Companion gets Tuya Smart Life QR activation, discovery of several BLE keyboards and one-click pairing mode; the keyboard status bar shows pairing mode.
- **2026-09-14 Firmware / Companion (v0.2 hardware)**: LCD settings page, wrapped chat history, session switching, status bar feedback, automatic speech-recognition fallback, and installation of the Kiro Crew status Hooks.
- **2026-09-01 Hardware v0.2 (old silkscreen v1.2.0)**: expansion board revision 1.2 exported (schematic, PCB, SVG) and checked against its netlist.

## 2026-08

- **2026-08-23 / 24 Hardware v0.2, first revision (old number v1.0)**: schematic, PCB and BOM exports of expansion board v1.0, with 5 mechanical keys, a 5-way joystick, an 18P LCD and an expansion-board USB.
- **2026-08-20 Project**: the repository is created.

---

## Quick map

| Project line | Hardware | Firmware | Companion | Notes |
|---|---|---|---|---|
| v0.1 | External ESP32 reference design | none | none | The inspiration for this project; not in this repository |
| v0.2 | Expansion board v1.0 / v1.2 (old silkscreen, equal to v0.2) | 0.1.x, archived 0.2.17 | 0.1.x | 5 keys + joystick + 18P LCD |
| v0.3 | v0.3.0, v0.3.1 low-profile, v0.3.2 standard, v0.3.3 standard | from 0.3.19 | from 0.3.0 | 6 keys + EC11 + 12P LCD, the current iteration |

The hardware pin and version index is [hardware/pinmap/README.md](../hardware/pinmap/README.md).
