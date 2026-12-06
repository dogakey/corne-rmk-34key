# Corne v4 34-Key RMK Firmware (`corne-rmk-34key`)

[한국어](README.md) | **English**

Unofficial 34-key [RMK](https://github.com/rmk-rs/rmk) firmware for the Corne v4 (foostan crkbd rev4.1, wired RP2040 split).
Two variants are included: `regular` (no rotary encoders) and `knob` (two rotary encoders, one per half).
Keymaps and layers can be edited live in [Vial](https://get.vial.today/) and are saved to onboard flash.

> **Note**
> - This is not official firmware from the PCB designer or seller. Provided as-is under `MIT OR Apache-2.0` without warranty.
> - Flash the matching UF2 image to each half (`central` on the left, `peripheral` on the right).

## Two Variants

| Item | `regular` (standard Corne v4) | `knob` (2-knob Corne v4) |
|---|---|---|
| Target board | Corne v4 (RP2040, no encoders) | Corne v4 (RP2040, 1 encoder per half on `PIN_6`/`PIN_7`) |
| 34-key layout, HRM, Han/Eng, RGB | Same | Same |
| Outer columns (6 keys) | Standard keys kept (`Esc`/`Caps`/`Tab`, `Backspace`/`Enter`/`RShift`) | Same |
| Inner extra keys (4 keys) | Top: screenshot & next track; bottom: `MissionControl`/`Win+Tab` & play/pause | Same |
| Initial base layer (fresh flash) | Layer 1 (Windows/Linux, `default_layer_win`) | Layer 0 (macOS) |
| Rotary encoders | None | Left: brightness (`BrightnessUp`/`Down`), Right: volume (`AudioVolUp`/`Down`) |

## Features

### Home-row mods and flow tap

Hold for the modifier, tap for the character.

| Left hand | Right hand |
|---|---|
| `A` Ctrl · `S` Alt · `D` Gui · `F` Shift · `Z` Shift | `J` Shift · `K` Gui · `L` Alt · `;` pos `Enter` (Ctrl) · `M` Shift · `/` Shift |

- Tapping term is `220 ms` (`hold_timeout`), same-hand rolls stay taps (`unilateral_tap = true`), and cross-hand press-and-release resolves as hold (`permissive_hold = true`).
- Bottom-row `Z`, `M`, and `/` (`SLASH_SHIFT` profile) support tap-then-hold character repeat within `220 ms` (`quick_tap_timeout = 220ms`).
- **Why flow tap is off (`enable_flow_tap = false`)**: In Korean typing, double consonants (ㅆ, ㄸ, etc.) are frequently typed using the right-hand `J` Shift immediately after a right-hand vowel. With flow tap enabled, that Shift is forced into the letter `j`, causing typos at speed (e.g. "왔다" becoming "와ㅓㅅ다"). Flow tap is therefore disabled across all profiles.
- On the Windows/Linux base layer (1), holding `L` sends `LAlt` (avoiding Windows Korean IME's lone `RAlt` toggle) and holding `Enter` sends `LCtrl` (avoiding Linux kr104's `RCtrl` Hanja binding).

### Four thumb keys (34-key system)

| Position | Tap | Hold |
|---|---|---|
| Left outer (arm side) | Delete word (macOS `Option+Backspace`, Windows/Linux `Ctrl+Backspace`). Tap then hold within `200 ms` to repeat | Edit layer (4) after `220 ms`. Uses `normal_mode`, so rolling into the next key still sends Delete word |
| Left inner (center) | One-shot symbol layer (macOS layer 3, Windows/Linux layer 6, 60 s timeout) | Number layer (2) immediately when another key is pressed (`hold_on_other_press`) |
| Right inner (center) | `Space` | Repeats `Space` (no delay) |
| Right outer (arm side) | Han/Eng toggle (`User13`) | See Han/Eng rules below |

- Holding both left thumb keys (Number layer 2 + Edit layer 4) activates the Function layer (5, `tri_layer`).

### Hangul/English key rules (`User13`)

- **macOS (Layer 0)**: Enable **"Use the Caps Lock key to switch to and from ABC"** in System Settings → Keyboard → Input Sources. The firmware sends 100 ms CapsLock pulses.
  - From Korean, pressing the key switches to English immediately; typing English while holding and then releasing returns to Korean.
  - From English, tapping switches to Korean; typing while holding stays in English.
  - Double-tapping within `350 ms` re-syncs the keyboard's internal state to Korean.
  - Holding alone without another key (`>= 220 ms` hold threshold then raw CapsLock down; `>= 440 ms` latches CapsLock) turns on macOS CapsLock.
  - Consecutive CapsLock signals are spaced at least `220 ms` apart (`HANGUL_MAC_GAP_MS = 220`) so macOS does not drop them.
- **Windows / Linux (Layer 1)**: Sends `Lang1`.
  - Holding while typing temporarily switches to English from Korean and restores Korean on release.
  - Holding alone for `>= 250 ms` cancels the toggle (`HANGUL_HOLD_CANCEL_MS = 250`).
  - Double-tapping within `350 ms` re-syncs the internal state to Korean.

### RGB status lighting and debouncing

- Drives 23 WS2812 LEDs per half (`GP10`, `PIO1`) directly in `src/rgb_status.rs` (10 built-in effects).
- When layers 2–6, Han/Eng hold, or modifiers (Cmd/Win/Ctrl/Alt/Shift) are active, only relevant keys are lit in their status color while others turn off.
- When two or more modifiers are held, only keys shared by every held modifier's highlight list light up in lime green. Enter is included in the Ctrl, Cmd, Shift, and Alt highlights (not Win).
- The Han/Eng key stays dim grey when idle and white while held. While host Caps Lock is active, both `KC_CAPS` and the Han/Eng key light bright white with a minimum brightness floor of `128` so Caps Lock stays visible even at the lowest brightness setting (still off when lighting is disabled or USB is suspended).
- The default rainbow flow effect (`Cycle Left/Right`) flows left-to-right in Windows/Linux mode and right-to-left in macOS mode (synced to the peripheral half).
- Entering the bootloader (Layer 5 `Bootloader` key, VIA command, etc.) turns off all central LEDs before jumping so bootloader entry is visually clear.
- Brightness uses an 8-bit `0–255` range applied in a single final stage to both effects and status highlights. Brightness keys (`User7`/`User8`) adjust in ~25% proportional steps down to a minimum of `1` (use the RGB toggle `User0` to turn lighting off).
- Current limiting computes the per-half R+G+B sum cap as `(USB_BUDGET_MA - NON_LED_MA) * LED_MARGIN_PCT / 100 / 2 * 255 / MA_PER_CH255` and scales the entire frame down uniformly when exceeded.
- Uses RMK's `fast` (eager) debouncer at `28 ms`.

## Keymap Tables

Derived directly from `regular/keyboard.toml` and `knob/keyboard.toml`.
Both variants keep standard keys on the outer columns (cols 0 and 11).

### Layer 0 (macOS base) / Layer 1 (Windows & Linux base)

| Row | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Esc | Q | W | E | R | T | Y | U | I | O | P | Backspace |
| 1 | Caps | A (Ctrl) | S (Alt) | D (Gui) | F (Shift) | G | H | J (Shift) | K (Gui) | L (Alt\*) | Enter (Ctrl\*) | Enter |
| 2 | Tab | Z (LShift) | X | C | V | B | N | M (RShift) | `,` | `.` | `/` (RShift) | RShift |
| Thumb | | | | Del word / Edit(4) | `No` | Sym OSL(3/6) / Num(2) | Space | `No` | Han/Eng (`User13`) | | | |

- `*` macOS (Layer 0): `L` hold = `RAlt`, `Enter` hold = `RCtrl`, Del word = `Option+Backspace`, Symbol one-shot = Layer 3.
- `*` Windows/Linux (Layer 1): `L` hold = `LAlt`, `Enter` hold = `LCtrl`, Del word = `Ctrl+Backspace`, Symbol one-shot = Layer 6.
- Inner-left top extra key (`0,6`): `Cmd+Shift+3` on macOS, `PrintScreen` on Windows/Linux.
- Inner-right top extra key: next track (`MediaNextTrack`).
- Inner bottom extra keys: left `MissionControl` (macOS) / `Win+Tab` (Windows), right play/pause (`MediaPlayPause`).

### Layer 2: Numbers (hold left inner thumb)

| Row | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 0 |
| 1 | `_` | `_` | `_` | `_` | `` ` `` | `-` | `=` | `[` | `]` | `\` |
| 2 | `No` | `No` | `No` | `No` | `No` | `;` | `'` | `,` | `.` | `/` |

### Layer 3: Symbol one-shot, macOS (tap left inner thumb)

| Row | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `!` | `@` | `#` | `$` | `%` | `^` | `&` | `*` | `(` | `)` |
| 1 | `_` | `_` | `_` | `_` | `~` | `_` | `+` | `{` | `}` | `\|` |
| 2 | Cmd+Z | Cmd+X | Cmd+C | Cmd+V | Cmd+Shift+Z | `:` | `"` | `<` | `>` | `?` |

- Left outer thumb (`3,3`) = `LShift` (cancels pending one-shot without typing a character).

### Layer 6: Symbol one-shot, Windows/Linux (tap left inner thumb)

| Row | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `!` | `@` | `#` | `$` | `%` | `^` | `&` | `*` | `(` | `)` |
| 1 | `_` | `_` | `_` | `_` | `~` | `_` | `+` | `{` | `}` | `\|` |
| 2 | Ctrl+Z | Ctrl+X | Ctrl+C | Ctrl+V | Ctrl+Y | `:` | `"` | `<` | `>` | `?` |

- Left outer thumb (`3,3`) = `LShift` (cancels pending one-shot without typing a character).

### Layer 4: Edit / Navigation (hold left outer thumb `220 ms`)

| Row | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Esc | `No` | ↑ | `No` | `No` | Home | PgUp | `No` | `No` | `No` |
| 1 | Tab | ← | ↓ | → | `No` | End | PgDn | `No` | `No` | `No` |
| 2 | Shift+Tab | `No` | `No` | `No` | `No` | Backspace | Delete | ← | → | `No` |

### Layer 5: Function / Media / RGB / OS Mode (hold Num + Edit thumbs together)

| Row | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | F1 | F2 | F3 | F4 | F5 | F6 | F7 | F8 | F9 | F10 |
| 1 | `_` | `_` | `_` | `_` | F11 | F12 | Play/Pause | Vol− | Vol+ | CapsLock |
| 2 | Bootloader | RGB Toggle (`User0`) | Bri− (`User8`) | Bri+ (`User7`) | macOS mode (`PDF(0)`) | Windows mode (`PDF(1)`) | Mute | Prev | Next | Next RGB Mode (`User1`) |

## Build from Source

Requires [rustup](https://rustup.rs/), the `thumbv6m-none-eabi` target, `flip-link`, `elf2uf2-rs`, `git`, and GNU `patch`.

```bash
rustup target add thumbv6m-none-eabi
cargo install flip-link elf2uf2-rs

./scripts/setup.sh
./scripts/build.sh regular   # or ./scripts/build.sh knob
```

- `scripts/setup.sh`: clones upstream [`rmk-rs/rmk`](https://github.com/rmk-rs/rmk) at commit `e90ceaf7` into `rmk/` and applies `rmk-patch/0001-corne-34key.patch`.
- `scripts/setup.sh` also vendors `embassy-rp 0.10.0` and applies `embassy-rp-patch/0001-usb-remote-wakeup.patch` (RP2040 USB remote wakeup, which upstream leaves unsupported).
- `scripts/build.sh regular|knob`: builds release `central` and `peripheral` binaries and writes `build/corne_<variant>_central.uf2`, `build/corne_<variant>_peripheral.uf2`, and `build/SHA256SUMS`.

## Flashing

1. **Enter UF2 bootloader**: For each half separately, hold the **inner-top extra key (`[0,6]`)** while plugging in USB (or double-tap reset / use the Layer 5 `Bootloader` key). An `RPI-RP2` drive will mount.
2. **Copy UF2 files**:
   - Copy `build/corne_<variant>_central.uf2` to the left half (`RPI-RP2`)
   - Copy `build/corne_<variant>_peripheral.uf2` to the right half (`RPI-RP2`)
3. Each half reboots automatically after flashing. Connect the halves with a TRRS cable and plug USB into the left (`central`) half.

## Customizing Keys with Vial & Storage Notes

1. Connect the left (`central`) half via USB and open the [Vial app](https://get.vial.today/) or [vial.rocks](https://vial.rocks/) in Chrome/Edge. The keyboard definition (`vial.json`) is embedded in the firmware.
2. To unlock protected actions in Vial, hold `[0,0]` and `[0,1]` together.
3. **Stored keymap persistence**: Because RMK stores the keymap in flash (`storage`), flashing a new build with the same layer count and matrix schema preserves your previously saved keymap. To apply updated defaults from `keyboard.toml`, either edit them in Vial or temporarily flash a build with `clear_layout = true` under `[storage]` and then reflash the normal build.
4. **Tap/hold profiles**: Reassigning a tap/hold key in Vial replaces its custom Morse profile (`HRM`, `SLASH_SHIFT`, `SPC`, etc.) with the default profile. Edit `keyboard.toml` and rebuild if you want to change home-row or thumb tap/hold behavior.

## Known Limitations

- The keyboard cannot read macOS's actual input source state. If the internal state drifts out of sync, double-tap the Han/Eng key to re-sync to Korean.

## Changelog

### v0.1.2-beta
- Light the Han/Eng key bright white alongside `KC_CAPS` while host Caps Lock is active, with a minimum brightness floor of `128`.
- Reverse rainbow flow (`Cycle Left/Right`) to right-to-left in macOS mode (Layer 0); Windows/Linux mode keeps left-to-right.
- Turn off all central LEDs before jumping to the UF2 bootloader.
- Fix a rare stuck-modifier bug in RMK (double layer-cache pop on the same event and missing `ModifierEvent` when replacing/removing a modifier at the same key position).

## License

Dual-licensed under `MIT OR Apache-2.0` ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)). Original authors and third-party components are listed in [NOTICE.md](NOTICE.md).
