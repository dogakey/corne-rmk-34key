# Corne v4 34키 RMK 펌웨어 (`corne-rmk-34key`)

**한국어** | [English](README.en.md)

Corne v4(foostan crkbd rev4.1, RP2040 유선 스플릿)용 **비공식** 34키 [RMK](https://github.com/rmk-rs/rmk) 펌웨어입니다.
노브가 없는 일반판(`regular`)과 좌우 로터리 인코더 2개가 달린 노브판(`knob`) 두 가지를 제공합니다.
[Vial](https://get.vial.today/)에서 키 배치·레이어를 바꿀 수 있고, 바뀐 내용은 키보드 플래시에 저장됩니다.

> **주의**
> - 원설계자·판매사의 공식 펌웨어가 아닙니다. 사용에 따른 책임은 사용자에게 있습니다(`MIT OR Apache-2.0` 무보증).
> - 왼쪽(central)과 오른쪽(peripheral)에 각각 맞는 UF2 파일을 구워야 합니다.

## 두 가지 버전

| 항목 | `regular` (일반 Corne v4) | `knob` (2노브 Corne v4) |
|---|---|---|
| 대상 보드 | Corne v4 (RP2040, 인코더 없음) | Corne v4 (RP2040, 좌우 인코더 각 1개, `PIN_6`/`PIN_7`) |
| 34키 배열·홈로우·한/영·RGB | 동일 | 동일 |
| 바깥 열 6칸 | 기본 키 유지 (`Esc`/`Caps`/`Tab`, `Backspace`/`Enter`/`RShift`) | 동일 |
| 안쪽 추가 키 4칸 | 위: 화면 캡처·다음 곡, 아래: `MissionControl`/`Win+Tab`·재생/정지 | 동일 |
| 기본 시작 레이어(저장값 없을 때) | 레이어 1 (Windows/Linux, `default_layer_win`) | 레이어 0 (macOS) |
| 로터리 인코더 | 없음 | 왼쪽 밝기(`BrightnessUp`/`Down`), 오른쪽 볼륨(`AudioVolUp`/`Down`) |

## 기능

### 홈로우 수식키와 flow tap

누르고 있으면 수식키, 톡 치면 글자입니다.

| 왼손 | 오른손 |
|---|---|
| `A` Ctrl · `S` Alt · `D` Gui · `F` Shift · `Z` Shift | `J` Shift · `K` Gui · `L` Alt · `;` 자리 `Enter`(Ctrl) · `M` Shift · `/` Shift |

- 판정 시간은 `220ms`(`hold_timeout`), 같은 손 키와 겹치면 글자로 처리(`unilateral_tap = true`), 다른 손 키를 눌렀다 떼면 수식키로 처리(`permissive_hold = true`)합니다.
- 아랫줄 `Z`·`M`·`/`(`SLASH_SHIFT` 프로필)는 톡 뒤 `220ms` 안에 다시 누르고 있으면 해당 글자가 연속 반복됩니다(`quick_tap_timeout = 220ms`).
- **flow tap을 끈 사유(`enable_flow_tap = false`)**: 한글 쌍자음(ㅆ·ㄸ 등)은 오른손 모음 바로 뒤에 오른손 `J` Shift로 치는 일이 많습니다. flow tap이 켜져 있으면 직전 글자 직후의 Shift가 글자 `j`로 바뀌어 빠르게 칠 때 오타가 납니다(예: 「왔다」 → 「와ㅓㅅ다」). 그래서 모든 프로필에서 flow tap을 껐습니다.
- Windows/Linux 레이어(1)에서는 `L` 홀드를 `LAlt`(Windows 한국어 입력기에서 단독 `RAlt`가 한/영으로 먹지 않게), `Enter` 홀드를 `LCtrl`(Linux kr104 자판에서 `RCtrl`이 한자로 쓰이지 않게)로 배정했습니다.

### 엄지 4키 (34키 체계)

| 위치 | 톡 | 누르고 있기 |
|---|---|---|
| 왼손 바깥(왼팔 쪽) | 단어 지우기 (macOS `Option+Backspace`, Windows/Linux `Ctrl+Backspace`). 톡 뒤 `200ms` 내 다시 누르고 있으면 반복 | `220ms` 넘으면 편집 레이어(4). `normal_mode`라 직후 다음 글자를 눌러도 단어 지우기로 처리 |
| 왼손 안쪽(가운데) | 기호 한 글자 원샷 (macOS 레이어 3, Windows/Linux 레이어 6, 타임아웃 60초) | 다른 키를 누르는 즉시 숫자 레이어(2, `hold_on_other_press`) |
| 오른손 안쪽(가운데) | `Space` | `Space` 반복 (지연 없음) |
| 오른손 바깥(오른팔 쪽) | 한/영 전환 (`User13`) | 아래 한/영 규칙 참고 |

- 왼손 두 엄지(숫자 레이어 2 + 편집 레이어 4)를 함께 누르면 기능 레이어(5, `tri_layer`)가 열립니다.

### 한/영 키 규칙 (`User13`)

- **macOS (레이어 0)**: 시스템 설정 → 키보드 → 입력 소스에서 **「Caps Lock으로 입력 소스 전환」**을 켜야 합니다. 키보드가 CapsLock 100ms 펄스를 보내 전환합니다.
  - 한글 상태에서 한/영 키를 누르면 곧바로 영문으로 바뀌고, 누른 채 영문을 치고 떼면 한글로 돌아옵니다.
  - 영문 상태에서는 톡 치면 한글로 바뀌고, 누른 채 쳐도 영문이 유지됩니다.
  - 350ms 안에 두 번 빠르게 톡(더블탭)하면 키보드가 추적하는 한/영 상태를 한글로 맞춥니다.
  - 다른 키 없이 길게 누르면(`220ms` 홀드 판정 후 CapsLock 누름 유지, `440ms` 이상에서 CapsLock 고정) macOS 기본 동작대로 영문 대문자 고정(CapsLock)이 켜집니다.
  - macOS가 연속된 CapsLock 신호를 놓치지 않도록 신호 사이를 `220ms` 이상 띄웁니다.
- **Windows / Linux (레이어 1)**: 한/영 키(`Lang1`)를 보냅니다.
  - 한글 상태에서 누른 채 치면 그동안만 영문으로 입력되고 떼면 한글로 복귀합니다.
  - 다른 키 없이 `250ms` 이상 누르고 있으면 전환을 취소합니다.
  - 350ms 안에 두 번 빠르게 톡(더블탭)하면 한글 상태로 맞춥니다.

### 상태 강조 RGB 조명 및 디바운스

- 각 절반의 WS2812 23개(`GP10`, `PIO1`)를 `src/rgb_status.rs`에서 직접 구동합니다(기본 효과 10종).
- 레이어(2~6)·한/영 누름·수식키(Cmd/Win/Ctrl/Alt/Shift)가 활성이면 쓸 수 있는 키만 상태색으로 켜고 나머지를 끕니다.
- 수식키를 두 개 이상 함께 누르면 눌린 수식키 모두에 해당하는 키만 연두색으로 켭니다. Enter는 Ctrl·Cmd·Shift·Alt 강조에 포함됩니다(Win 제외).
- 한/영 키는 평상시 회색, 누르는 동안 흰색으로 표시합니다. 호스트 Caps Lock이 켜진 동안 `KC_CAPS` 키와 한/영 키를 밝은 흰색으로 표시하며, 밝기를 최저로 내려도 구분되도록 최소 밝기 `128`을 유지합니다(조명 끔·USB 절전 시 꺼짐).
- 기본 무지개 효과(`Cycle Left/Right`)는 Windows/Linux 모드에서 왼쪽→오른쪽, macOS 모드에서 오른쪽→왼쪽으로 흐릅니다(오른쪽 절반에도 자동 동기화).
- 부트로더에 진입할 때(레이어 5 `Bootloader` 키, VIA 명령 등) 왼쪽(central) LED를 모두 끈 뒤 점프해 진입 여부를 눈으로 바로 확인할 수 있습니다.
- 밝기는 0~255 8비트 단일 단계로 효과와 상태 강조 모두에 적용됩니다. 밝기 키(`User7`/`User8`)는 약 25% 비율 단계로 오르내리며 최소값은 1입니다(끄기는 조명 토글 `User0` 사용).
- 전류 보호 상한은 `(USB_BUDGET_MA - NON_LED_MA) * LED_MARGIN_PCT / 100 / 2 * 255 / MA_PER_CH255` 식으로 계산해 절반당 R+G+B 합이 넘으면 프레임 전체를 같은 비율로 낮춥니다.
- 채터링 방지는 `fast`(eager) 디바운서 `28ms`입니다.

## 레이아웃 표

아래 표는 `regular/keyboard.toml`과 `knob/keyboard.toml` 기준입니다.
두 버전 모두 좌우 바깥 열(열 0·11)에 기본 키가 있습니다.

### 레이어 0 (macOS 기본) / 레이어 1 (Windows·Linux 기본)

| 줄 | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Esc | Q | W | E | R | T | Y | U | I | O | P | Backspace |
| 1 | Caps | A (Ctrl) | S (Alt) | D (Gui) | F (Shift) | G | H | J (Shift) | K (Gui) | L (Alt\*) | Enter (Ctrl\*) | Enter |
| 2 | Tab | Z (LShift) | X | C | V | B | N | M (RShift) | `,` | `.` | `/` (RShift) | RShift |
| 엄지 | | | | 단어 지우기 / 편집(4) | `No` | 기호 원샷(3/6) / 숫자(2) | Space | `No` | 한/영 (`User13`) | | | |

- `*` macOS(레이어 0): `L` 홀드=`RAlt`, `Enter` 홀드=`RCtrl`, 단어 지우기=`Option+Backspace`, 기호 원샷=레이어 3.
- `*` Windows/Linux(레이어 1): `L` 홀드=`LAlt`, `Enter` 홀드=`LCtrl`, 단어 지우기=`Ctrl+Backspace`, 기호 원샷=레이어 6.
- 안쪽 추가 키 위쪽 왼쪽(`0,6`): macOS `Cmd+Shift+3`, Windows/Linux `PrintScreen`.
- 안쪽 추가 키 위쪽 오른쪽: 다음 곡(`MediaNextTrack`).
- 안쪽 추가 키 아래쪽: 왼쪽 `MissionControl`(macOS) / `Win+Tab`(Windows), 오른쪽 재생/정지(`MediaPlayPause`).

### 레이어 2: 숫자 (왼손 안쪽 엄지 누름)

| 줄 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 0 |
| 1 | `_` | `_` | `_` | `_` | `` ` `` | `-` | `=` | `[` | `]` | `\` |
| 2 | `No` | `No` | `No` | `No` | `No` | `;` | `'` | `,` | `.` | `/` |

### 레이어 3: 기호 원샷, macOS (왼손 안쪽 엄지 톡)

| 줄 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `!` | `@` | `#` | `$` | `%` | `^` | `&` | `*` | `(` | `)` |
| 1 | `_` | `_` | `_` | `_` | `~` | `_` | `+` | `{` | `}` | `\|` |
| 2 | Cmd+Z | Cmd+X | Cmd+C | Cmd+V | Cmd+Shift+Z | `:` | `"` | `<` | `>` | `?` |

- 엄지 왼쪽 바깥(`3,3`) = `LShift` (입력 없이 원샷 대기 취소).

### 레이어 6: 기호 원샷, Windows·Linux (왼손 안쪽 엄지 톡)

| 줄 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `!` | `@` | `#` | `$` | `%` | `^` | `&` | `*` | `(` | `)` |
| 1 | `_` | `_` | `_` | `_` | `~` | `_` | `+` | `{` | `}` | `\|` |
| 2 | Ctrl+Z | Ctrl+X | Ctrl+C | Ctrl+V | Ctrl+Y | `:` | `"` | `<` | `>` | `?` |

- 엄지 왼쪽 바깥(`3,3`) = `LShift` (입력 없이 원샷 대기 취소).

### 레이어 4: 편집·이동 (왼손 바깥 엄지 `220ms` 누름)

| 줄 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Esc | `No` | ↑ | `No` | `No` | Home | PgUp | `No` | `No` | `No` |
| 1 | Tab | ← | ↓ | → | `No` | End | PgDn | `No` | `No` | `No` |
| 2 | Shift+Tab | `No` | `No` | `No` | `No` | Backspace | Delete | ← | → | `No` |

### 레이어 5: 기능·미디어·조명·OS 전환 (숫자 + 편집 엄지 동시 누름)

| 줄 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | F1 | F2 | F3 | F4 | F5 | F6 | F7 | F8 | F9 | F10 |
| 1 | `_` | `_` | `_` | `_` | F11 | F12 | 재생/정지 | 볼륨− | 볼륨+ | CapsLock |
| 2 | Bootloader | 조명 켬/끔 (`User0`) | 밝기− (`User8`) | 밝기+ (`User7`) | macOS 모드 (`PDF(0)`) | Windows 모드 (`PDF(1)`) | 음소거 | 이전 곡 | 다음 곡 | 다음 조명 효과 (`User1`) |

## 직접 빌드하기

[rustup](https://rustup.rs/)과 RP2040 타깃, `flip-link`, `elf2uf2-rs`, `git`, GNU `patch`가 필요합니다.

```bash
rustup target add thumbv6m-none-eabi
cargo install flip-link elf2uf2-rs

./scripts/setup.sh
./scripts/build.sh regular   # 또는 ./scripts/build.sh knob
```

- `scripts/setup.sh`: upstream [`rmk-rs/rmk`](https://github.com/rmk-rs/rmk) 커밋 `e90ceaf7`을 `rmk/`에 받아 `rmk-patch/0001-corne-34key.patch`를 적용합니다.
- `scripts/setup.sh`는 `embassy-rp 0.10.0`도 받아 `embassy-rp-patch/0001-usb-remote-wakeup.patch`를 적용합니다(upstream이 지원하지 않는 RP2040 USB 원격 깨우기).
- `scripts/build.sh regular|knob`: `central`과 `peripheral`을 릴리스 빌드한 뒤 `build/corne_<variant>_central.uf2`, `build/corne_<variant>_peripheral.uf2`, `build/SHA256SUMS`를 만듭니다.

## 펌웨어 굽기

1. **부트로더 진입**: 왼쪽(central)과 오른쪽(peripheral)을 각각 **안쪽 추가 키 위쪽(`[0,6]`)을 누른 채** USB 케이블에 꽂습니다(또는 보드 리셋 스위치 두 번 / 레이어 5 `Bootloader` 키). 컴퓨터에 `RPI-RP2` 이동식 드라이브가 나타납니다.
2. **복사**:
   - 왼쪽 절반(USB 연결 쪽) `RPI-RP2` 드라이브에 `build/corne_<variant>_central.uf2` 복사
   - 오른쪽 절반 `RPI-RP2` 드라이브에 `build/corne_<variant>_peripheral.uf2` 복사
3. 복사가 끝나면 자동으로 재부팅됩니다. 좌우를 TRRS 케이블로 연결하고 왼쪽(central)에 USB 케이블을 꽂아 사용합니다.

## Vial로 키 바꾸기와 키맵 저장 주의

1. 왼쪽(central)을 USB로 연결하고 [Vial 앱](https://get.vial.today/) 또는 Chrome·Edge에서 [vial.rocks](https://vial.rocks/)를 엽니다. 키보드 정의(`vial.json`)는 펌웨어에 내장되어 있습니다.
2. 보안 잠금 해제가 필요하면 왼쪽 `[0,0]`과 `[0,1]` 키를 함께 누릅니다.
3. **저장 키맵 유지 주의**: 키보드 플래시(`storage`)에 키맵이 저장되므로, 레이어 수와 매트릭스 구조가 같은 새 펌웨어를 구워도 기존에 저장된 키맵이 유지됩니다. `keyboard.toml`의 새 기본 키맵을 그대로 덮어쓰려면 Vial에서 직접 바꾸거나, `[storage]`에 `clear_layout = true`를 넣고 한 번 구워 초기화한 뒤 `clear_layout`을 빼고 다시 구워야 합니다.
4. **탭/홀드 프로필 주의**: Vial에서 탭/홀드 키를 새로 배정하면 `keyboard.toml`에 지정한 Morse 프로필(`HRM`, `SLASH_SHIFT`, `SPC` 등) 대신 기본 프로필이 적용됩니다. 홈로우나 엄지 탭/홀드 동작을 바꾸려면 `keyboard.toml`을 고쳐 다시 빌드하세요.

## 알려진 한계

- 키보드는 macOS의 실제 입력 소스 상태를 읽을 수 없습니다. 한/영 추적 상태가 화면과 어긋나면 한/영 키를 빠르게 두 번(더블탭) 눌러 한글 상태로 맞춥니다.

## 변경 이력

### v0.1.2-beta
- Caps Lock이 켜진 동안 한/영 키도 `KC_CAPS`와 함께 밝은 흰색으로 표시하고, 밝기가 낮을 때도 최소 밝기 `128`을 유지합니다.
- macOS 모드(레이어 0)에서는 무지개 흐름(`Cycle Left/Right`)이 오른쪽→왼쪽으로 흐릅니다(Windows/Linux 모드는 기존 왼쪽→오른쪽 유지).
- 부트로더 진입 직전 central LED를 모두 끈 뒤 점프하도록 수정했습니다.
- RMK 수식키 상태가 드물게 고정되던 버그(한 이벤트에서 레이어 캐시 이중 꺼냄 및 같은 위치 키 등록·해제 시 `ModifierEvent` 누락)를 수정했습니다.

## 라이선스

`MIT OR Apache-2.0` 이중 라이선스입니다([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)). 원저작자와 외부 구성 요소는 [NOTICE.md](NOTICE.md)에 정리했습니다.
