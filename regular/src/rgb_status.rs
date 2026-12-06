//! WS2812 RGB status lighting (Corne v4: 23 LEDs per half, GP10, PIO1; PIO0 is used by split serial).
//! WS2812 조명 (Corne v4: 한쪽당 23개, GP10, PIO1 사용 — PIO0은 좌우 시리얼이 씀).
//!
//! Features / 기능:
//! - 10 lighting effects + state highlight + always-on Hangul/Eng key indicator (grey) + layer entry key
//!   indicator + Caps Lock indicator (white) + peripheral disconnect indicator (red).
//! - 효과 10종 + 상태 강조 + 한/영 키 상시 표시(회색) + 레이어 진입 키 표시 + Caps Lock 표시(흰색) + 오른쪽 연결 표시(빨강).
//! - 상태 강조: 레이어(2~6)·한/영 누름·Cmd(Gui)·Ctrl·Alt·Shift 중 하나가 활성이면 해당 키만 상태색으로 켜고 나머지는
//!   끈다(흐르는 효과 색이 강조 색과 섞여 보이지 않게). 판정은 왼쪽이 실시간 키맵(Vial 변경 포함)을 읽어서 한다.
//! - 한/영 키(Action::User(13)): 자리는 레이어마다 실시간 키맵으로 찾는다. 평상시에는 효과 조명 위에 덮어
//!   회색(40,40,40)으로 항상 표시하고(조명 끔·USB 절전·소등 요청 시 꺼짐), 다른 상태 강조 중에도
//!   점등 대상이 아니면 회색을 유지한다. 누르는 동안에는 그 키 LED만 흰색(255,255,255, 맥·윈 공통)으로 켠다.
//! - 레이어 진입 키(왼쪽 TH·단어 지우기 키): 레이어가 열린 동안 그 레이어 색으로 켠다(L2 TH, L3·L6 TH, L4 단어 지우기,
//!   L5 둘 다). 레이어가 열려 있지 않으면 단어 지우기 키는 가장 약한 빨강, 누르는 동안 흰색. 상태 강조보다 우선.
//! - 수식 강조 색은 키 이름으로 정한다: Cmd 회청색, Win 파랑, Ctrl 청록, Alt 초록, Shift 분홍.
//! - Caps Lock(호스트 LED 상태): 호스트의 Caps Lock 이 켜져 있는 동안 실시간 키맵의 KC_CAPS 키와 한/영 키 LED 를
//!   흰색(200,200,200)으로 켠다. 다른 상태 강조 중에도 유지하며, 조명 끔·USB 절전·소등 요청 시 꺼진다.
//! - 조절 키 = Vial User 키 USER00~USER12(vial.json customKeycodes). 12 = 무지개(Cycle Left/Right)로 바로 전환. 왼쪽(central)이 처리·저장.
//! - 좌우 동기화: RMK 유선 스플릿은 사용자 메시지를 못 보내므로 LayerChangeEvent 값을 나눠 쓴다.
//!     0x00~0x0F 실제 레이어(heartbeat 포함)
//!     0x10~0x6F 오른쪽 마스크 조각: 0x10 + 조각번호(0~5)*16 + 4비트
//!     0x70~0x7D 강조 상태 확정: 0x70 | 상태(HL_*) — 이때 받아 둔 마스크를 highlight 에 적용
//!     0x7E      오른쪽 Caps Lock 점등 마스크 확정(HL_CAPS_MASK) — 받아 둔 마스크를 caps_mask 에 적용
//!     0x7F      오른쪽 한/영 키 위치 마스크 확정(HL_HANGUL_MASK) — 받아 둔 마스크를 hangul_mask 에 적용
//!     0x80~0xFF 조명 설정 프레임(field 0~7 = Settings; field 5 = val 상위 4비트, field 7 = val 하위 4비트)
//!   2초마다 실제 레이어 값 하나를 보내 연결 heartbeat 로 쓴다. 설정·한/영·Caps·강조 전체 재전송은 오른쪽 키 입력이
//!   RESYNC_IDLE 동안 없을 때만 4단계로 나눠 보내고(24슬롯 채널 여유 유지), 그 밖에는 바뀐 마스크 조각만 보낸다.
//! - 좌우 시리얼은 한 선을 번갈아 쓰는 반이중이라 양쪽이 동시에 보내면 메시지가 깨져 버려지고, RMK 는 재전송도
//!   키 상태 재동기화도 하지 않는다. 오른쪽 키 뗌이 빠지면 왼쪽은 계속 눌린 것으로 알아 호스트가 자동 반복한다.
//!   그래서 왼쪽은 오른쪽으로 보내는 양을 줄이고, 오른쪽은 뗀 키가 아직 떼어져 있으면 RELEASE_RESEND 시점에 뗌을 다시 보낸다.
//!   이미 뗀 키의 뗌을 또 받아도 왼쪽에는 영향이 없다(오른쪽에는 탭/홀드 키가 없고 USER 키는 누를 때만 동작).
//! - 소등: USB 가 Configured 가 아니거나(호스트 잠자기·구성 전) 호스트가 VIA CustomSetValue(채널 0, id 1)로 bit0=1을 보낸 동안
//!   양쪽 조명을 끈다(노트북 덮개 닫힘용). 저장된 설정은 바꾸지 않고, 오른쪽에는 enabled=0 프레임으로 전달한다.
//!   잠든 호스트·충전기에 꽂은 경우도 Configured 가 아니므로 꺼진다. 호스트 도구 없이 동작하는 부분은 여기까지다.
//!   오른쪽은 왼쪽 신호를 한 번도 받지 못한 동안 꺼 두고, 받은 뒤 끊기면 빨강.

// central·peripheral 바이너리가 이 모듈을 공유하므로 각자 상대편 구조체는 안 씀
#![allow(dead_code)]

use core::sync::atomic::Ordering;

use embassy_rp::Peri;
use embassy_rp::peripherals::{PIN_10, PIO1};
use embassy_rp::pio::program as pio;
use embassy_rp::pio::{Common, Config, FifoJoin, Pio, ShiftConfig, ShiftDirection, StateMachine};
use embassy_time::{Duration, Instant};
use fixed::types::U24F8;
use rmk::event::{
    ActionEvent, KeyboardEvent, KeyboardEventPos, LayerChangeEvent, LedIndicatorEvent, ModifierEvent,
    publish_event,
};
use rmk::input_device::rotary_encoder::Direction;
use rmk::keymap::KeyMap;
use rmk::macros::processor;
use rmk::types::action::{Action, KeyAction};
use rmk::types::connection::UsbState;
use rmk::types::keycode::{HidKeyCode, KeyCode};

embassy_rp::bind_interrupts!(pub struct LedIrqs {
    PIO1_IRQ_0 => embassy_rp::pio::InterruptHandler<PIO1>;
});

const NUM_LEDS: usize = 23;
/// Total USB current budget for the keyboard (mA, USB descriptor max power)
/// 키보드 전체 최대 USB 전류 예산(mA, USB 기술자 신고값)
const USB_BUDGET_MA: u32 = 450;
/// Non-LED current draw (mA, estimated: 2 controllers + 46 LEDs idle + misc)
/// LED 외 소비 전류(mA, 추정: 컨트롤러 2개 + LED 46개 대기 + 기타)
const NON_LED_MA: u32 = 100;
/// Allowed share of the LED current budget (%, safety margin)
/// LED 할당 전류 중 허용 비율(%, 안전 여유)
const LED_MARGIN_PCT: u32 = 80;
/// Current draw of one channel at 255 (mA, nominal estimate)
/// 채널 하나 최대값(255)일 때 소비 전류(mA, 추정)
const MA_PER_CH255: u32 = 12;
/// Per-half R+G+B sum cap for current protection (2975 with defaults); scales the frame down uniformly when exceeded.
/// 절반당 R+G+B 합계 상한(전류 보호, 기본값 기준 2975). 넘으면 프레임 전체를 같은 비율로 낮춘다.
const POWER_SUM_LIMIT: u32 =
    (USB_BUDGET_MA - NON_LED_MA) * LED_MARGIN_PCT / 100 / 2 * 255 / MA_PER_CH255;
const LINK_TIMEOUT: Duration = Duration::from_secs(5);
const HEARTBEAT: Duration = Duration::from_secs(2);
/// 오른쪽 키 입력이 이만큼 없을 때만 설정·강조 전체를 재전송(오른쪽이 보내는 중일 때 충돌을 피함)
const RESYNC_IDLE: Duration = Duration::from_millis(500);
/// 오른쪽 키를 뗀 뒤 뗌 신호를 다시 보내는 시점(뗀 시각 기준)
const RELEASE_RESEND: [Duration; 2] = [Duration::from_millis(30), Duration::from_millis(200)];
/// 재전송을 기다리는 뗌 신호 최대 개수(넘치면 가장 오래된 것을 덮는다)
const MAX_RESEND: usize = 8;
const SAVE_DELAY: Duration = Duration::from_secs(3);
const STORAGE_SLOT: u8 = 0;
const SETTINGS_VERSION: u8 = 3; // 3: 8-bit val (0~255), migrates v2 val*17 / val 8비트(0~255) 확장 — 버전 2 저장값은 val×17로 변환해 이어받음

// ---------------------------------------------------------------------------
// LED 배치표: QMK crkbd rev4_1/standard/keyboard.json rgb_matrix.layout 그대로
// (절반 기준 row, col, x, y). x: 0~224(양쪽 통합 좌표), y: 0~64
// ---------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct LedPos {
    row: u8,
    col: u8,
    x: u8,
    y: u8,
}
const fn lp(row: u8, col: u8, x: u8, y: u8) -> LedPos {
    LedPos { row, col, x, y }
}
#[rustfmt::skip]
const LEFT_LEDS: [LedPos; NUM_LEDS] = [
    lp(3, 5, 95, 63), lp(2, 5, 85, 39), lp(1, 5, 85, 21), lp(0, 5, 85, 4),
    lp(0, 4, 68, 2), lp(1, 4, 68, 19), lp(2, 4, 68, 37), lp(3, 4, 80, 58),
    lp(3, 3, 60, 55), lp(2, 3, 50, 35), lp(1, 3, 50, 13), lp(0, 3, 50, 0),
    lp(0, 2, 33, 3), lp(1, 2, 33, 20), lp(2, 2, 33, 37), lp(2, 1, 16, 42),
    lp(1, 1, 16, 24), lp(0, 1, 16, 7), lp(0, 0, 0, 7), lp(1, 0, 0, 24),
    lp(2, 0, 0, 41), lp(0, 6, 103, 17), lp(1, 6, 103, 24),
];
#[rustfmt::skip]
const RIGHT_LEDS: [LedPos; NUM_LEDS] = [
    lp(3, 5, 129, 63), lp(2, 5, 139, 39), lp(1, 5, 139, 21), lp(0, 5, 139, 4),
    lp(0, 4, 156, 2), lp(1, 4, 156, 19), lp(2, 4, 156, 37), lp(3, 4, 144, 58),
    lp(3, 3, 164, 55), lp(2, 3, 174, 35), lp(1, 3, 174, 13), lp(0, 3, 174, 0),
    lp(0, 2, 191, 3), lp(1, 2, 191, 20), lp(2, 2, 191, 37), lp(2, 1, 208, 42),
    lp(1, 1, 208, 24), lp(0, 1, 208, 7), lp(0, 0, 224, 7), lp(1, 0, 224, 24),
    lp(2, 0, 224, 41), lp(0, 6, 122, 17), lp(1, 6, 122, 24),
];
const CENTER_X: i32 = 112;
const CENTER_Y: i32 = 32;

// ---------------------------------------------------------------------------
// 설정
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Solid = 0,
    Breathing,
    CycleAll,
    CycleLeftRight,
    CycleOutIn,
    RainbowStatic,
    ReactiveSimple,
    Splash,
    Raindrops,
    TypingHeatmap,
}
const MODE_COUNT: u8 = 10;
impl Mode {
    fn from_u8(v: u8) -> Self {
        match v % MODE_COUNT {
            0 => Mode::Solid,
            1 => Mode::Breathing,
            2 => Mode::CycleAll,
            3 => Mode::CycleLeftRight,
            4 => Mode::CycleOutIn,
            5 => Mode::RainbowStatic,
            6 => Mode::ReactiveSimple,
            7 => Mode::Splash,
            8 => Mode::Raindrops,
            _ => Mode::TypingHeatmap,
        }
    }
}

/// sat/speed: 0~15 (4-bit split frame), hue/val: 0~255 / sat·speed는 0~15 단계(스플릿 프레임 4비트에 맞춤), hue·val은 0~255
#[derive(Clone, Copy, PartialEq, Eq)]
struct Settings {
    enabled: bool,
    layer_indicator: bool,
    mode: u8,
    hue: u8,
    sat: u8,
    val: u8,
    speed: u8,
}
impl Settings {
    const DEFAULT: Self = Self {
        enabled: true,
        layer_indicator: true,
        mode: Mode::CycleLeftRight as u8, // 기본 = 왼→오 무지개
        hue: 0,
        sat: 15,
        val: 204,
        speed: 7,
    };
    fn to_bytes(self) -> [u8; 8] {
        [
            SETTINGS_VERSION,
            self.enabled as u8 | (self.layer_indicator as u8) << 1,
            self.mode,
            self.hue,
            self.sat,
            self.val,
            self.speed,
            0,
        ]
    }
    fn from_bytes(b: &[u8]) -> Option<Self> {
        if b.len() < 7 {
            return None;
        }
        let val = match b[0] {
            SETTINGS_VERSION => b[5],
            2 => b[5].min(15) * 17,
            _ => return None,
        };
        Some(Self {
            enabled: b[1] & 1 != 0,
            layer_indicator: b[1] & 2 != 0,
            mode: b[2] % MODE_COUNT,
            hue: b[3],
            sat: b[4].min(15),
            val,
            speed: b[6].min(15),
        })
    }
    /// Split frame: 0x80 | field<<4 | nibble
    /// field 0: bit0=enabled, bit1=layer_indicator, bit2=mac_mode (default layer 0)
    /// field 5 = val high nibble, field 7 = val low nibble
    /// 스플릿 프레임: 0x80 | field<<4 | nibble
    /// field 0: bit0=enabled, bit1=layer_indicator, bit2=mac_mode(기본 레이어 0)
    /// field 5 = val 상위 4비트, field 7 = val 하위 4비트
    fn frames(&self, mac_mode: bool) -> [u8; 8] {
        let f = |field: u8, v: u8| 0x80 | (field << 4) | (v & 0x0F);
        [
            f(
                0,
                self.enabled as u8 | ((self.layer_indicator as u8) << 1) | ((mac_mode as u8) << 2),
            ),
            f(1, self.mode),
            f(2, self.hue >> 4),
            f(3, self.hue & 0x0F),
            f(4, self.sat),
            f(5, self.val >> 4),
            f(6, self.speed),
            f(7, self.val & 0x0F),
        ]
    }
    fn apply_frame(&mut self, frame: u8, mac_mode: &mut bool) {
        let v = frame & 0x0F;
        match (frame >> 4) & 0x07 {
            0 => {
                self.enabled = v & 1 != 0;
                self.layer_indicator = v & 2 != 0;
                *mac_mode = v & 4 != 0;
            }
            1 => self.mode = v % MODE_COUNT,
            2 => self.hue = (self.hue & 0x0F) | (v << 4),
            3 => self.hue = (self.hue & 0xF0) | v,
            4 => self.sat = v,
            5 => self.val = (self.val & 0x0F) | (v << 4),
            6 => self.speed = v,
            7 => self.val = (self.val & 0xF0) | v,
            _ => {}
        }
    }
    fn sat8(&self) -> u8 {
        (self.sat as u16 * 255 / 15) as u8
    }
}

/// Brightness up key (User7): ~+25% proportional step, min +1, max 255
/// 밝기 올림 키(User7): 약 +25% 비율 단계, 최소 +1, 최대 255
fn step_val_up(val: u8) -> u8 {
    ((val as u16 + 1).max(val as u16 * 5 / 4)).min(255) as u8
}

/// Brightness down key (User8): ~-20% proportional step, min -1, floor 1 (use User0 to turn off)
/// 밝기 내림 키(User8): 약 -20% 비율 단계, 최소 -1, 최저 1(끄기는 User0)
fn step_val_down(val: u8) -> u8 {
    (val.saturating_sub(1).min((val as u16 * 4 / 5) as u8)).max(1)
}

/// Dark state check (USB not configured or host VIA CustomSetValue bit 0 = 1; upper bits ignored)
/// 소등 여부 판정(USB 미연결 또는 호스트 VIA CustomSetValue 비트 0 = 1). 상위 비트는 무시한다.
fn is_dark(usb_configured: bool, custom_value: u8) -> bool {
    !usb_configured || custom_value & 1 != 0
}

// ---------------------------------------------------------------------------
// 색 계산
// ---------------------------------------------------------------------------
type Rgb = (u8, u8, u8);

/// Per-channel brightness scaling: ceil(c * val / 255). Returns 0 if c==0 or val==0, else >= 1.
/// 채널별 밝기 적용: ceil(c * val / 255). c=0 또는 val=0이면 0, 그 외 0이 아닌 채널은 1 이상 유지.
fn scale_channel(c: u8, val: u8) -> u8 {
    ((c as u32 * val as u32 + 254) / 255) as u8
}

/// Single-stage RGB brightness scaling / RGB 밝기 단일 단계 적용
fn scale_rgb(c: Rgb, val: u8) -> Rgb {
    (scale_channel(c.0, val), scale_channel(c.1, val), scale_channel(c.2, val))
}

/// Minimum brightness for Caps Lock indicator keys (KC_CAPS and Hangul/Eng; mid-range of 0..=255)
/// 캡스락 표시 키(KC_CAPS·한/영) 최소 밝기(0~255 중간값)
const CAPS_MIN_VAL: u8 = 128;

/// Final output stage: apply brightness to every LED (min CAPS_MIN_VAL for Caps Lock indicator keys), then apply POWER_SUM_LIMIT.
/// 출력 직전 단일 단계: 모든 LED에 밝기 적용(캡스락 표시 키는 최소 CAPS_MIN_VAL) 후 전류 상한(POWER_SUM_LIMIT) 적용.
fn apply_brightness_and_limit(colors: &[Rgb; NUM_LEDS], val: u8, caps_mask: u32) -> [Rgb; NUM_LEDS] {
    let mut limited = *colors;
    let caps_val = val.max(CAPS_MIN_VAL);
    for (i, c) in limited.iter_mut().enumerate() {
        let v = if caps_mask & (1 << i) != 0 { caps_val } else { val };
        *c = scale_rgb(*c, v);
    }
    let sum: u32 = limited.iter().map(|c| c.0 as u32 + c.1 as u32 + c.2 as u32).sum();
    if sum > POWER_SUM_LIMIT {
        for c in limited.iter_mut() {
            let f = |x: u8| (x as u32 * POWER_SUM_LIMIT / sum) as u8;
            *c = (f(c.0), f(c.1), f(c.2));
        }
    }
    limited
}

/// QMK hsv_to_rgb와 같은 방식(h,s,v 0~255)
fn hsv(h: u8, s: u8, v: u8) -> Rgb {
    if s == 0 {
        return (v, v, v);
    }
    let region = h / 43;
    let rem = (h as u16 - region as u16 * 43) * 6;
    let v16 = v as u16;
    let s16 = s as u16;
    let p = ((v16 * (255 - s16)) >> 8) as u8;
    let q = ((v16 * (255 - ((s16 * rem) >> 8))) >> 8) as u8;
    let t = ((v16 * (255 - ((s16 * (255 - rem)) >> 8))) >> 8) as u8;
    match region {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

// ---------------------------------------------------------------------------
// 상태 강조
// ---------------------------------------------------------------------------
/// 강조 상태 (4비트, 0x70 | state 로 오른쪽에 전달)
const HL_NONE: u8 = 0;
const HL_LAYER_NUM: u8 = 1; // 레이어 2(숫자): 노랑
const HL_LAYER_SYM: u8 = 2; // 레이어 3·6(기호): 살구
const HL_LAYER_NAV: u8 = 3; // 레이어 4(편집): 빨강
const HL_SHIFT: u8 = 4;     // Shift: 분홍
/// 보조 수식 판정(맥 Ctrl / 윈·리눅스 Win). 표시 색은 compute() 끝에서 키 이름 색 코드(HL_COLOR_*)로 바꾼다.
const HL_MOD_SUB: u8 = 5;
/// 주 수식 판정(맥 Cmd / 윈·리눅스 Ctrl). 표시 색은 compute() 끝에서 키 이름 색 코드(HL_COLOR_*)로 바꾼다.
const HL_MOD_MAIN: u8 = 6;
/// 수식 강조 색 코드(키 이름 기준, 오른쪽에 이 값으로 전달): Ctrl 청록 / Cmd 회청색 / Win 파랑
const HL_COLOR_CTRL: u8 = 5;
const HL_COLOR_CMD: u8 = 6;
const HL_COLOR_WIN: u8 = 11;
/// 한/영 키를 누르고 있는 동안(맥, 기본 레이어 0): 그 키만 흰색
const HL_HANGUL_MAC: u8 = 7;
/// Alt(macOS Option): 모드별 Alt 단축키만 초록
const HL_ALT: u8 = 8;
const HL_LAYER_FN: u8 = 9; // 레이어 5(F키·시스템): 진한 주황
/// 한/영 키를 누르고 있는 동안(윈·리눅스, 기본 레이어 != 0): 그 키만 흰색(맥과 같은 색, 코드는 호환 때문에 유지)
const HL_HANGUL_WIN: u8 = 10;
/// Modifier combo (2+ of Ctrl/Gui/Alt/Shift held): lime green on the intersection keys only
/// 수식키 겹침(Ctrl·Gui·Alt·Shift 중 2개 이상 동시 누름): 교집합 키만 연두
const HL_COMBO: u8 = 12;
/// 오른쪽 Caps Lock 점등 마스크 확정(0x7E): pending_mask → caps_mask, highlight 상태는 유지
const HL_CAPS_MASK: u8 = 14;
/// 오른쪽 한/영 키 위치 마스크 확정(0x7F): pending_mask → hangul_mask, highlight 상태는 유지
const HL_HANGUL_MASK: u8 = 15;
/// Firmware Hangul/English toggle User key (`HANGUL_USER_ID` in the RMK patch) / 펌웨어 한/영 토글 User 키(RMK 패치의 HANGUL_USER_ID)
const HANGUL_USER: u8 = 13;
/// 기본 레이어(0 맥, 1 윈도우)보다 위 레이어만 강조한다.
const BASE_LAYERS: u8 = 2;
/// 현재 모드 전환 키 깜박임 반주기(켜짐·꺼짐 각각), 초당 2회
const MODE_BLINK_HALF_MS: u64 = 250;
/// 한/영 키 유선 평상시 색(회색, 그 키만)
const HANGUL_IDLE_RGB: Rgb = (40, 40, 40);
/// Caps Lock 켜짐 시 Caps 키 색(흰색, 그 키만)
const CAPS_ON_RGB: Rgb = (200, 200, 200);

/// 레이어 진입 키(왼쪽 절반 row, col): TH(톡 = 기호 원샷, 홀드 = 숫자 L2)와 단어 지우기 키(톡 = 단어 지우기, 홀드 = 편집 L4).
/// 둘을 함께 누르면 L5. 레이어가 열린 동안 그 레이어 색으로 켠다.
/// 왼쪽(central)만 판단한다. 오른쪽 절반은 좌우 동기화에 이 정보를 싣지 않는다.
const ENTRY_TH: (u8, u8) = (3, 5);
const ENTRY_WDEL: (u8, u8) = (3, 3);
/// 단어 지우기 키 평상시 색(가장 약한 빨강)
const IDLE_KEY_RGB: Rgb = (8, 0, 0);
/// 단어 지우기 키를 누르는 동안의 색(레이어가 열리기 전, 흰색)
const IDLE_PRESS_RGB: Rgb = (200, 200, 200);

fn layer_to_state(layer: u8) -> u8 {
    match layer {
        2 => HL_LAYER_NUM,
        3 | 6 => HL_LAYER_SYM,
        4 => HL_LAYER_NAV,
        _ => HL_LAYER_FN,
    }
}

fn is_layer_state(state: u8) -> bool {
    matches!(state, HL_LAYER_NUM | HL_LAYER_SYM | HL_LAYER_NAV | HL_LAYER_FN)
}

/// 강조 키 색(최대 밝기, 전류 제한은 show()에서 프레임 전체에 같은 비율로 적용)
fn highlight_rgb(state: u8) -> Rgb {
    match state {
        HL_LAYER_NUM => (255, 150, 0),    // 숫자(2): 진노랑(키캡 노랑에 맞춤)
        HL_LAYER_SYM => (255, 170, 90),   // 기호(3, 6): 살구
        HL_LAYER_NAV => (255, 0, 0),      // 편집(4): 빨강
        HL_LAYER_FN => (255, 60, 0),      // F키·시스템(5): 진한 주황
        HL_SHIFT => (255, 0, 116),        // Shift: 분홍
        HL_COLOR_CMD => (150, 150, 170),  // Cmd(맥 주 수식): 회청색
        HL_COLOR_CTRL => (0, 220, 170),   // Ctrl(맥 보조 수식 / 윈·리눅스 주 수식): 청록
        HL_COLOR_WIN => (0, 100, 255),    // Win(윈·리눅스 보조 수식): 파랑
        HL_HANGUL_MAC => (255, 255, 255), // 한/영 누름(맥): 흰색
        HL_HANGUL_WIN => (255, 255, 255), // 한/영 누름(윈·리눅스): 흰색
        HL_ALT => (0, 255, 0),            // Alt/Option: 초록
        HL_COMBO => (200, 255, 0),        // Modifier combo (2+): lime green / 수식키 겹침(2개 이상): 연두
        _ => (90, 255, 90),               // 예비
    }
}
const OFF_LINK: Rgb = (40, 0, 0);

#[derive(Clone, Copy, PartialEq, Eq)]
struct Highlight {
    state: u8,
    /// LED 인덱스별 비트(이 절반 기준)
    mask: u32,
}
impl Highlight {
    const NONE: Self = Self { state: HL_NONE, mask: 0 };
}

/// 펌웨어 한/영 키(Action::User(13)) 여부
fn is_hangul_key(a: KeyAction) -> bool {
    matches!(
        a,
        KeyAction::Single(Action::User(HANGUL_USER))
            | KeyAction::Tap(Action::User(HANGUL_USER))
            | KeyAction::TapHold(Action::User(HANGUL_USER), _, _)
    )
}

/// Caps Lock 키(KC_CAPS) 여부
fn is_caps_key(a: KeyAction) -> bool {
    hid_of(a) == Some(HidKeyCode::CapsLock)
}

/// 키 동작에서 대표 HID 키코드를 꺼낸다(탭홀드는 탭 쪽).
fn hid_of(a: KeyAction) -> Option<HidKeyCode> {
    let action = match a {
        KeyAction::Single(x) | KeyAction::Tap(x) | KeyAction::TapHold(x, _, _) => x,
        _ => return None,
    };
    match action {
        Action::Key(KeyCode::Hid(h)) | Action::KeyWithModifier(h, _) => Some(h),
        _ => None,
    }
}

/// 레이어 강조 대상: 그 레이어에 실제로 무언가 배정된 키(투명·없음 제외)
fn is_assigned(a: KeyAction) -> bool {
    !matches!(a, KeyAction::No | KeyAction::Transparent | KeyAction::Single(Action::No))
}

/// 진입 키 색 (TH, 단어 지우기). layer = 현재 최상위 레이어, layer_shown = 레이어 강조 표시 설정, wdel_down = 단어 지우기 키 눌림.
/// None 이면 기존 표시(효과·상태 강조)를 그대로 둔다.
/// 레이어가 열려 있지 않으면(수식·한/영 강조 중 포함) 단어 지우기 키는 가장 약한 빨강, 누르는 동안 흰색.
fn entry_key_rgb(layer: u8, layer_shown: bool, wdel_down: bool) -> (Option<Rgb>, Option<Rgb>) {
    let wdel_idle = Some(if wdel_down { IDLE_PRESS_RGB } else { IDLE_KEY_RGB });
    if !layer_shown || layer < BASE_LAYERS {
        return (None, wdel_idle);
    }
    let state = layer_to_state(layer);
    let on = Some(highlight_rgb(state));
    match state {
        HL_LAYER_NUM => (on, wdel_idle),
        HL_LAYER_SYM => (on, None),
        HL_LAYER_NAV => (None, on),
        _ => (on, on),
    }
}

/// 수식 강조 판정 상태 → 키 이름 색 코드. 맥: 주 = Cmd, 보조 = Ctrl / 윈·리눅스: 주 = Ctrl, 보조 = Win.
fn mod_color_state(state: u8, win: bool) -> u8 {
    match state {
        HL_MOD_MAIN => if win { HL_COLOR_CTRL } else { HL_COLOR_CMD },
        HL_MOD_SUB => if win { HL_COLOR_WIN } else { HL_COLOR_CTRL },
        s => s,
    }
}

/// LED 별 덮어쓸 색(None = 기존 표시 유지, 이 절반 기준)
type Overlay = [Option<Rgb>; NUM_LEDS];
const NO_OVERLAY: Overlay = [None; NUM_LEDS];

/// Shift 강조 대상: Shift 로 입력 결과가 달라지는 키(글자·숫자·기호)
/// 지금 기본 레이어로 가는 맥/윈 전환 키
fn is_mode_key(a: KeyAction, mode: u8) -> bool {
    matches!(a, KeyAction::Single(Action::PersistentDefaultLayer(l) | Action::DefaultLayer(l)) if l == mode)
}

fn is_shiftable(h: HidKeyCode) -> bool {
    (HidKeyCode::A <= h && h <= HidKeyCode::Kc0)
        || (HidKeyCode::Minus <= h && h <= HidKeyCode::Slash)
        || h == HidKeyCode::NonusBackslash
        || h == HidKeyCode::Enter
}

/// Cmd(Gui) 강조 대상: macOS 공통 단축키
fn is_cmd_key(h: HidKeyCode) -> bool {
    use HidKeyCode::*;
    matches!(
        h,
        A | C | V | X | Z | S | F | N | T | W | R | P | Q | H | M | Comma | Grave | Space | Tab | Left | Right | Enter
    )
}

/// 윈도우·리눅스 Win(Gui) 강조 대상: E F P R Tab , .
fn is_win_gui_key(h: HidKeyCode) -> bool {
    use HidKeyCode::*;
    matches!(h, E | F | P | R | Tab | Comma | Dot)
}

/// Ctrl highlight targets (macOS): tmux (B prefix, D detach/EOF, S session list), shell (C interrupt, Z suspend, L clear, R history search),
/// Ctrl 강조 대상(macOS 기준): tmux(B 접두키, D 분리·EOF, S 목록), 셸(C 중지, Z 일시정지, L 지우기, R 기록 검색),
/// 줄 편집(A/E 처음·끝, U/K/W 지우기, P/N 이전·다음 명령), 시스템(←→ 데스크톱, ↑ Mission Control, Tab 탭 전환),
/// Emacs 식 편집(B/F 글자 이동, H 백스페이스, O 줄 열기, T 글자 바꾸기, V 화면 아래로, Y 붙여넣기, G 취소, X 접두키)
fn is_ctrl_key(h: HidKeyCode) -> bool {
    use HidKeyCode::*;
    matches!(
        h,
        A | B | C | D | E | F | G | H | K | L | N | O | P | R | S | T | U | V | W | X | Y | Z | Left | Right | Up | Tab | Enter
    )
}

/// Alt 강조 대상. macOS(모드 0) Option: ←→ 단어 이동·Backspace 단어 지우기·Enter, Windows Alt: Tab 창 전환·F4 닫기·←→ 뒤로/앞으로·Enter
fn is_alt_key(h: HidKeyCode, mode: u8) -> bool {
    use HidKeyCode::*;
    if mode == 0 {
        matches!(h, Left | Right | Backspace | Enter)
    } else {
        matches!(h, Tab | F4 | Left | Right | Enter)
    }
}

/// Modifier kind (shared by single-modifier and combo highlight lists)
/// 수식키 종류(단독 표시와 겹침 표시가 같은 목록 함수를 공유)
#[derive(Clone, Copy, PartialEq, Eq)]
enum ModKind {
    Ctrl,
    Gui,
    Alt,
    Shift,
}

/// Currently held modifiers (left/right combined)
/// 현재 눌린 수식키 상태(좌우 구분 없음)
#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct ModState {
    ctrl: bool,
    gui: bool,
    alt: bool,
    shift: bool,
}

impl ModState {
    fn count(self) -> u8 {
        self.ctrl as u8 + self.gui as u8 + self.alt as u8 + self.shift as u8
    }
}

/// Check whether a key belongs to a modifier's highlight list (shared by single and combo)
/// 수식키 종류별 점등 목록 판정(단독·겹침 공용)
fn is_mod_key(kind: ModKind, h: HidKeyCode, mode: u8) -> bool {
    let win = mode != 0;
    match kind {
        ModKind::Ctrl => if win { is_ctrl_key(h) || is_cmd_key(h) } else { is_ctrl_key(h) },
        ModKind::Gui => if win { is_win_gui_key(h) } else { is_cmd_key(h) },
        ModKind::Alt => is_alt_key(h, mode),
        ModKind::Shift => is_shiftable(h),
    }
}

/// Check whether a key should light up for the held modifiers: single list if 1 held, intersection if 2+
/// 눌린 수식키 조합에 대한 점등 여부: 단독이면 해당 목록, 2개 이상이면 누른 수식키 목록의 교집합
fn is_mods_key(mods: ModState, h: HidKeyCode, mode: u8) -> bool {
    if mods.count() == 0 {
        return false;
    }
    (!mods.ctrl || is_mod_key(ModKind::Ctrl, h, mode))
        && (!mods.gui || is_mod_key(ModKind::Gui, h, mode))
        && (!mods.alt || is_mod_key(ModKind::Alt, h, mode))
        && (!mods.shift || is_mod_key(ModKind::Shift, h, mode))
}

/// Resolve highlight state (priority: layers 2..6 > Hangul held > 2+ modifiers (HL_COMBO) > single modifier)
/// 강조 상태 결정(우선순위: 레이어 2~6 > 한/영 누름 > 수식키 2개 이상(HL_COMBO) > 수식키 단독)
fn resolve_highlight_state(layer: u8, hangul_down: bool, mods: ModState, mode: u8) -> u8 {
    let win = mode != 0;
    if layer >= BASE_LAYERS {
        return layer_to_state(layer);
    }
    if hangul_down {
        return if !win { HL_HANGUL_MAC } else { HL_HANGUL_WIN };
    }
    if mods.count() >= 2 {
        return HL_COMBO;
    }
    if mods.ctrl {
        HL_COLOR_CTRL
    } else if mods.gui {
        if win { HL_COLOR_WIN } else { HL_COLOR_CMD }
    } else if mods.alt {
        HL_ALT
    } else if mods.shift {
        HL_SHIFT
    } else {
        HL_NONE
    }
}

/// Decode split frame (LayerChangeEvent byte), shared by peripheral receiver and host tests
/// 스플릿 프레임(LayerChangeEvent 바이트) 해석(peripheral 수신부와 호스트 시험 공용)
fn decode_split_frame(
    v: u8,
    settings: &mut Settings,
    mac_mode: &mut bool,
    pending_mask: &mut u32,
    highlight: &mut Highlight,
    hangul_mask: &mut u32,
    caps_mask: &mut u32,
) {
    match v {
        0x80..=0xFF => settings.apply_frame(v, mac_mode),
        0x70..=0x7F => {
            let state = v & 0x0F;
            if state == HL_HANGUL_MASK {
                *hangul_mask = *pending_mask;
            } else if state == HL_CAPS_MASK {
                *caps_mask = *pending_mask;
            } else {
                *highlight = Highlight {
                    state,
                    mask: *pending_mask,
                };
            }
        }
        0x10..=0x6F => {
            let idx = (v - 0x10) >> 4;
            let shift = idx as u32 * 4;
            *pending_mask = (*pending_mask & !(0x0F << shift)) | (((v & 0x0F) as u32) << shift);
        }
        // Raw layer value: display follows the highlight state frame
        // 실제 레이어 값: 표시는 강조 상태 프레임을 따른다
        _ => {}
    }
}

/// 0~255 삼각파
fn tri(x: u8) -> u8 {
    if x < 128 { x * 2 } else { (255 - x) * 2 }
}

fn isqrt(v: u32) -> u32 {
    if v == 0 {
        return 0;
    }
    let mut x = v;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + v / x) / 2;
    }
    x
}

// ---------------------------------------------------------------------------
// WS2812 드라이버 (embassy-rp pio_programs::ws2812와 같은 프로그램, DMA 대신 FIFO push)
// ---------------------------------------------------------------------------
struct Ws2812 {
    _common: Common<'static, PIO1>,
    sm: StateMachine<'static, PIO1, 0>,
}

impl Ws2812 {
    fn new(pio1: Peri<'static, PIO1>, pin: Peri<'static, PIN_10>) -> Self {
        const T1: u8 = 2;
        const T2: u8 = 5;
        const T3: u8 = 3;
        let Pio { mut common, mut sm0, .. } = Pio::new(pio1, LedIrqs);

        let side_set = pio::SideSet::new(false, 1, false);
        let mut a: pio::Assembler<32> = pio::Assembler::new_with_side_set(side_set);
        let mut wrap_target = a.label();
        let mut wrap_source = a.label();
        let mut do_zero = a.label();
        a.set_with_side_set(pio::SetDestination::PINDIRS, 1, 0);
        a.bind(&mut wrap_target);
        a.out_with_delay_and_side_set(pio::OutDestination::X, 1, T3 - 1, 0);
        a.jmp_with_delay_and_side_set(pio::JmpCondition::XIsZero, &mut do_zero, T1 - 1, 1);
        a.jmp_with_delay_and_side_set(pio::JmpCondition::Always, &mut wrap_target, T2 - 1, 1);
        a.bind(&mut do_zero);
        a.nop_with_delay_and_side_set(T2 - 1, 0);
        a.bind(&mut wrap_source);
        let prg = a.assemble_with_wrap(wrap_source, wrap_target);
        let prg = common.load_program(&prg);

        let mut cfg = Config::default();
        let out_pin = common.make_pio_pin(pin);
        cfg.set_out_pins(&[&out_pin]);
        cfg.set_set_pins(&[&out_pin]);
        cfg.use_program(&prg, &[&out_pin]);
        let clock_freq = U24F8::from_num(embassy_rp::clocks::clk_sys_freq() / 1000);
        let bit_freq = U24F8::from_num(800) * (T1 + T2 + T3) as u32;
        cfg.clock_divider = clock_freq / bit_freq;
        cfg.fifo_join = FifoJoin::TxOnly;
        cfg.shift_out = ShiftConfig {
            auto_fill: true,
            threshold: 24,
            direction: ShiftDirection::Left,
        };
        sm0.set_config(&cfg);
        sm0.set_enable(true);

        Self { _common: common, sm: sm0 }
    }

    /// FIFO가 비는 대로 채우는 busy-wait(23개 약 0.7ms)
    fn write(&mut self, colors: &[Rgb; NUM_LEDS]) {
        for &(r, g, b) in colors {
            let word = (u32::from(g) << 24) | (u32::from(r) << 16) | (u32::from(b) << 8);
            while !self.sm.tx().try_push(word) {}
        }
    }
}

// ---------------------------------------------------------------------------
// 효과 엔진 (양쪽 공용)
// ---------------------------------------------------------------------------
const MAX_HITS: usize = 8;

#[derive(Clone, Copy)]
struct Hit {
    x: u8,
    y: u8,
    at: Instant,
}

struct Engine {
    leds: Ws2812,
    map: &'static [LedPos; NUM_LEDS],
    start: Instant,
    /// ReactiveSimple: LED별 마지막 눌림 시각
    pressed_at: [Option<Instant>; NUM_LEDS],
    /// Splash: 최근 눌림 위치
    hits: [Option<Hit>; MAX_HITS],
    hit_next: usize,
    /// TypingHeatmap: LED별 열(0~255)
    heat: [u8; NUM_LEDS],
    heat_tick: Instant,
    /// Raindrops: LED별 현재 색상(hue)
    drops: [u8; NUM_LEDS],
    drop_tick: Instant,
    rng: u32,
    last: [Rgb; NUM_LEDS],
}

/// Pure per-frame color composition before brightness and current limiting (shared with host tests).
/// When `bootloader_off` is true, ignores highlights, Caps Lock, and entry keys and returns all (0,0,0).
/// 한 프레임의 최종 색 계산(밝기·전류 상한 적용 전 순수 함수, 호스트 시험 공용).
/// `bootloader_off == true`이면 강조·Caps·진입 키를 모두 무시하고 전부 (0,0,0)을 돌려준다.
fn compute_render_frame(
    effect_out: [Rgb; NUM_LEDS],
    s: &Settings,
    hl: Highlight,
    hangul_mask: u32,
    caps_mask: u32,
    entry: &Overlay,
    linked: bool,
    bootloader_off: bool,
) -> ([Rgb; NUM_LEDS], u8, u32) {
    if bootloader_off {
        return ([(0, 0, 0); NUM_LEDS], 255, 0);
    }
    if !linked {
        return ([OFF_LINK; NUM_LEDS], 255, 0);
    }
    if !s.enabled {
        return ([(0, 0, 0); NUM_LEDS], 255, 0);
    }
    let mut out = effect_out;
    let hl_active = s.layer_indicator && hl.state != HL_NONE;
    if hl_active {
        let on = highlight_rgb(hl.state);
        for (i, c) in out.iter_mut().enumerate() {
            *c = if hl.mask & (1 << i) != 0 { on } else { (0, 0, 0) };
        }
    }
    // 진입 키: 상태 강조보다 우선, 한/영·Caps 보다 먼저 그려 그쪽이 이기게 한다
    for (c, e) in out.iter_mut().zip(entry.iter()) {
        if let Some(rgb) = *e {
            *c = rgb;
        }
    }
    for (i, c) in out.iter_mut().enumerate() {
        if hangul_mask & (1 << i) != 0 && !(hl_active && (hl.mask & (1 << i) != 0)) {
            *c = HANGUL_IDLE_RGB;
        }
        if caps_mask & (1 << i) != 0 {
            *c = CAPS_ON_RGB;
        }
    }
    (out, s.val, caps_mask)
}

/// Phase-based stateless effect calculation (shared with host tests).
/// When `mac_mode` is true (default layer 0), CycleLeftRight flows right-to-left (`x + phase`); otherwise left-to-right (`x - phase`).
/// 위상(phase) 기반 무상태 효과 계산(호스트 시험 공용).
/// `mac_mode == true`(기본 레이어 0)이면 CycleLeftRight가 우→좌(`x + phase`), 아니면 좌→우(`x - phase`).
fn effect_stateless(
    mode: Mode,
    map: &[LedPos; NUM_LEDS],
    hue: u8,
    sat: u8,
    phase: u8,
    mac_mode: bool,
) -> Option<[Rgb; NUM_LEDS]> {
    let v: u8 = 255;
    let mut out = [(0u8, 0u8, 0u8); NUM_LEDS];
    match mode {
        Mode::Solid => out = [hsv(hue, sat, v); NUM_LEDS],
        Mode::Breathing => {
            let b = tri(phase) as u32;
            out = [hsv(hue, sat, (v as u32 * (b + 32) / 287) as u8); NUM_LEDS];
        }
        Mode::CycleAll => out = [hsv(hue.wrapping_add(phase), sat.max(128), v); NUM_LEDS],
        Mode::CycleLeftRight => {
            for (i, p) in map.iter().enumerate() {
                let h = if mac_mode {
                    hue.wrapping_add(p.x).wrapping_add(phase)
                } else {
                    hue.wrapping_add(p.x).wrapping_sub(phase)
                };
                out[i] = hsv(h, sat.max(128), v);
            }
        }
        Mode::CycleOutIn => {
            for (i, p) in map.iter().enumerate() {
                let dx = p.x as i32 - CENTER_X;
                let dy = (p.y as i32 - CENTER_Y) * 2;
                let d = isqrt((dx * dx + dy * dy) as u32) as u8;
                out[i] = hsv(hue.wrapping_add(d.wrapping_mul(2)).wrapping_add(phase), sat.max(128), v);
            }
        }
        Mode::RainbowStatic => {
            for (i, p) in map.iter().enumerate() {
                out[i] = hsv(hue.wrapping_add(p.x), sat.max(128), v);
            }
        }
        _ => return None,
    }
    Some(out)
}

impl Engine {
    fn new(pio1: Peri<'static, PIO1>, pin: Peri<'static, PIN_10>, map: &'static [LedPos; NUM_LEDS]) -> Self {
        let now = Instant::now();
        Self {
            leds: Ws2812::new(pio1, pin),
            map,
            start: now,
            pressed_at: [None; NUM_LEDS],
            hits: [None; MAX_HITS],
            hit_next: 0,
            heat: [0; NUM_LEDS],
            heat_tick: now,
            drops: [0; NUM_LEDS],
            drop_tick: now,
            rng: 0x1234_5678 ^ now.as_ticks() as u32,
            last: [(1, 1, 1); NUM_LEDS], // 첫 write가 반드시 일어나게
        }
    }

    fn rand(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    /// 이 절반의 키가 눌렸을 때(row 0~3, col 0~6 절반 기준)
    fn key_pressed(&mut self, row: u8, col: u8) {
        let now = Instant::now();
        for i in 0..NUM_LEDS {
            let p = self.map[i];
            if p.row == row && p.col == col {
                self.pressed_at[i] = Some(now);
                self.heat[i] = self.heat[i].saturating_add(48);
                self.hits[self.hit_next] = Some(Hit { x: p.x, y: p.y, at: now });
                self.hit_next = (self.hit_next + 1) % MAX_HITS;
            }
        }
    }

    fn fill(&mut self, c: Rgb) {
        let colors = [c; NUM_LEDS];
        self.show(&colors, 255, 0);
    }

    fn show(&mut self, colors: &[Rgb; NUM_LEDS], val: u8, caps_mask: u32) {
        let limited = apply_brightness_and_limit(colors, val, caps_mask);
        if limited != self.last {
            self.last = limited;
            self.leds.write(&limited);
        }
    }

    /// 한 프레임 그리기
    fn render(
        &mut self,
        s: &Settings,
        hl: Highlight,
        hangul_mask: u32,
        caps_mask: u32,
        entry: &Overlay,
        linked: bool,
        mac_mode: bool,
        bootloader_off: bool,
    ) {
        let base = if bootloader_off || !linked || !s.enabled {
            [(0, 0, 0); NUM_LEDS]
        } else {
            self.effect(s, mac_mode)
        };
        let (out, val, cm) =
            compute_render_frame(base, s, hl, hangul_mask, caps_mask, entry, linked, bootloader_off);
        self.show(&out, val, cm);
    }

    /// One frame of the current effect at full brightness 255 (brightness is applied once in show())
    /// 현재 효과의 한 프레임(최대 밝기 255 기준, 밝기는 show()에서 단일 단계로 적용)
    fn effect(&mut self, s: &Settings, mac_mode: bool) -> [Rgb; NUM_LEDS] {
        let v: u8 = 255;
        let now = Instant::now();
        let t_ms = now.duration_since(self.start).as_millis() as u32;
        // speed 0~15 → 시간 배율 1~16
        let speed = s.speed as u32 + 1;
        let phase = ((t_ms * speed) / 64) as u8; // speed 7(배율 8)에서 약 2초 한 바퀴
        let sat = s.sat8();
        let hue = s.hue;
        let mode = Mode::from_u8(s.mode);
        if let Some(out) = effect_stateless(mode, self.map, hue, sat, phase, mac_mode) {
            return out;
        }
        let mut out = [(0u8, 0u8, 0u8); NUM_LEDS];

        match mode {
            Mode::Solid | Mode::Breathing | Mode::CycleAll | Mode::CycleLeftRight | Mode::CycleOutIn | Mode::RainbowStatic => {}
            Mode::ReactiveSimple => {
                // 평소엔 기본색을 은은하게, 누른 키는 반대 색상으로 켜졌다가 기본색으로 돌아옴
                let fade_ms = 2000 / speed + 150;
                let base = hsv(hue, sat, v / 4);
                for i in 0..NUM_LEDS {
                    out[i] = match self.pressed_at[i] {
                        Some(at) => {
                            let e = now.duration_since(at).as_millis() as u32;
                            if e >= fade_ms {
                                self.pressed_at[i] = None;
                                base
                            } else {
                                let k = (255 - e * 255 / fade_ms) as u16; // 255 → 0
                                let vv = (v as u16 / 4 + (v as u16 - v as u16 / 4) * k / 255) as u8;
                                hsv(hue.wrapping_add(128), sat.max(160), vv)
                            }
                        }
                        None => base,
                    };
                }
            }
            Mode::Splash => {
                let base = hsv(hue, sat, v / 5);
                out = [base; NUM_LEDS];
                let wave_speed = 60 + speed * 20; // 좌표/초
                for h in self.hits.iter_mut() {
                    let Some(hit) = *h else { continue };
                    let e = now.duration_since(hit.at).as_millis() as u32;
                    let radius = e * wave_speed / 1000;
                    if radius > 255 {
                        *h = None;
                        continue;
                    }
                    for (i, p) in self.map.iter().enumerate() {
                        let dx = p.x as i32 - hit.x as i32;
                        let dy = (p.y as i32 - hit.y as i32) * 2;
                        let d = isqrt((dx * dx + dy * dy) as u32);
                        let diff = d.abs_diff(radius);
                        if diff < 24 {
                            let k = (24 - diff) * 255 / 24;
                            let fade = 255 - radius;
                            let vv = (v as u32 * k * fade / 65025) as u8;
                            let c = hsv(hue.wrapping_add((d * 2) as u8), sat.max(160), vv);
                            out[i] = (out[i].0.max(c.0), out[i].1.max(c.1), out[i].2.max(c.2));
                        }
                    }
                }
            }
            Mode::Raindrops => {
                let interval = 600 / speed + 40;
                if now.duration_since(self.drop_tick).as_millis() as u32 >= interval {
                    self.drop_tick = now;
                    let i = (self.rand() % NUM_LEDS as u32) as usize;
                    let off = (self.rand() % 96) as u8;
                    self.drops[i] = hue.wrapping_add(off).wrapping_sub(48);
                }
                for i in 0..NUM_LEDS {
                    out[i] = hsv(self.drops[i], sat.max(128), v);
                }
            }
            Mode::TypingHeatmap => {
                // 100ms마다 speed만큼 식음
                if now.duration_since(self.heat_tick).as_millis() >= 100 {
                    self.heat_tick = now;
                    for h in self.heat.iter_mut() {
                        *h = h.saturating_sub(speed as u8);
                    }
                }
                for i in 0..NUM_LEDS {
                    // 차가움(파랑 170) → 뜨거움(빨강 0)
                    let hh = 170u16.saturating_sub(self.heat[i] as u16 * 170 / 255) as u8;
                    let vv = (v as u32 * (40 + self.heat[i] as u32) / 295) as u8;
                    out[i] = hsv(hh, 255, vv);
                }
            }
        }
        out
    }
}

fn key_pos(e: &KeyboardEvent) -> Option<(u8, u8)> {
    match e.pos {
        KeyboardEventPos::Key(k) if e.pressed => Some((k.row, k.col)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 왼쪽(central)
// ---------------------------------------------------------------------------
#[processor(subscribe = [KeyboardEvent, ActionEvent, ModifierEvent, LedIndicatorEvent], poll_interval = 16)]
pub struct CentralRgb<'a> {
    engine: Engine,
    keymap: &'a KeyMap<'a>,
    settings: Settings,
    loaded: bool,
    dirty_since: Option<Instant>,
    last_heartbeat: Instant,
    shift: bool,
    ctrl: bool,
    gui: bool,
    alt: bool,
    /// 호스트 Caps Lock LED 상태
    caps_lock: bool,
    /// 오른쪽에 마지막으로 보낸 강조
    sent_right: Highlight,
    /// 오른쪽에 마지막으로 보낸 한/영 키 위치 마스크
    sent_right_hangul: u32,
    /// 오른쪽에 마지막으로 보낸 Caps Lock 점등 마스크
    sent_right_caps: u32,
    /// 오른쪽 pending_mask 에 마지막으로 보낸 값(변경 조각만 보내기용)
    sent_pending_mask: u32,
    /// resync 시 설정·한/영·Caps·강조 전체 재전송을 4단계로 나눠 보내 24슬롯 채널 여유 유지
    resync_phase: u8,
    /// 오른쪽에서 마지막으로 키 이벤트가 온 시각
    last_right_key: Instant,
    /// 소등 중(USB 절전 또는 호스트 요청). 저장 설정과 별개라 store 하지 않는다
    dark: bool,
    /// 한/영 키가 눌려 있음
    hangul_down: bool,
    /// 단어 지우기 키(ENTRY_WDEL) 눌림 상태
    wdel_down: bool,
    /// macOS mode (default layer 0) — controls CycleLeftRight direction and peripheral sync
    /// 맥 모드(기본 레이어 0) 여부 — CycleLeftRight 방향 전환 및 오른쪽 동기화용
    mac_mode: bool,
}

impl<'a> CentralRgb<'a> {
    pub fn new(pio1: Peri<'static, PIO1>, pin: Peri<'static, PIN_10>, keymap: &'a KeyMap<'a>) -> Self {
        let mut engine = Engine::new(pio1, pin, &LEFT_LEDS);
        let settings = Settings::DEFAULT;
        let mac_mode = keymap.default_layer() == 0;
        engine.fill((0, 0, 0));
        Self {
            engine,
            keymap,
            settings,
            loaded: false,
            dirty_since: None,
            last_heartbeat: Instant::now(),
            shift: false,
            ctrl: false,
            gui: false,
            alt: false,
            caps_lock: false,
            sent_right: Highlight::NONE,
            sent_right_hangul: u32::MAX,
            sent_right_caps: u32::MAX,
            sent_pending_mask: 0,
            resync_phase: 0,
            last_right_key: Instant::now(),
            dark: true,
            hangul_down: false,
            wdel_down: false,
            mac_mode,
        }
    }

    /// 실제로 보여 줄 설정: 소등 중이면 enabled 만 끈 사본
    fn shown(&self) -> Settings {
        let mut s = self.settings;
        if self.dark {
            s.enabled = false;
        }
        s
    }

    fn send_settings(&self) {
        for f in self.shown().frames(self.mac_mode) {
            publish_event(LayerChangeEvent(f));
        }
    }

    fn send_mask_nibbles(&mut self, mask: u32, full: bool) {
        for idx in 0..6u8 {
            let nibble = ((mask >> (idx * 4)) & 0x0F) as u8;
            let prev = ((self.sent_pending_mask >> (idx * 4)) & 0x0F) as u8;
            if full || nibble != prev {
                publish_event(LayerChangeEvent(0x10 + idx * 16 + nibble));
            }
        }
        self.sent_pending_mask = mask;
    }

    /// 오른쪽 강조: 마스크 조각을 먼저 보내고 상태 프레임으로 확정.
    /// full 이 아니면 지난번에 보낸 것과 다른 조각만 보낸다(오른쪽은 받은 조각을 계속 들고 있다).
    fn send_highlight(&mut self, hl: Highlight, full: bool) {
        self.send_mask_nibbles(hl.mask, full);
        publish_event(LayerChangeEvent(0x70 | hl.state));
        self.sent_right = hl;
    }

    /// 오른쪽 한/영 키 위치 마스크 전송: 마스크 조각을 보내고 0x7F(HL_HANGUL_MASK)로 확정.
    fn send_hangul_mask(&mut self, mask: u32, full: bool) {
        self.send_mask_nibbles(mask, full);
        publish_event(LayerChangeEvent(0x70 | HL_HANGUL_MASK));
        self.sent_right_hangul = mask;
    }

    /// 오른쪽 Caps Lock 점등 마스크 전송: 마스크 조각을 보내고 0x7E(HL_CAPS_MASK)로 확정.
    fn send_caps_mask(&mut self, mask: u32, full: bool) {
        self.send_mask_nibbles(mask, full);
        publish_event(LayerChangeEvent(0x70 | HL_CAPS_MASK));
        self.sent_right_caps = mask;
    }

    /// layer 에서 시작해 투명 키는 아래 레이어로 내려가며 실제 동작을 찾는다
    fn resolve(&self, layer: u8, row: u8, col: u8) -> KeyAction {
        let mut l = layer as usize;
        loop {
            let a = self.keymap.action_at_pos(l, row, col);
            if !matches!(a, KeyAction::Transparent) || l == 0 {
                return a;
            }
            l -= 1;
        }
    }

    /// 왼쪽 진입 키 덮어쓰기 색
    fn compute_entry(&self, layer: u8) -> Overlay {
        let (th, wdel) = entry_key_rgb(layer, self.settings.layer_indicator, self.wdel_down);
        let mut ov = NO_OVERLAY;
        for (i, p) in LEFT_LEDS.iter().enumerate() {
            if (p.row, p.col) == ENTRY_TH {
                ov[i] = th;
            } else if (p.row, p.col) == ENTRY_WDEL {
                ov[i] = wdel;
            }
        }
        ov
    }

    /// 지금 상태의 (왼쪽 강조, 오른쪽 강조, 왼쪽 한/영 마스크, 오른쪽 한/영 마스크, 왼쪽 Caps 마스크, 오른쪽 Caps 마스크, 왼쪽 진입 키).
    /// 우선순위: 레이어 > 한/영 > 주 수식(맥 Cmd / 윈·리눅스 Ctrl) > 보조 수식(맥 Ctrl / 윈·리눅스 Win) > Alt > Shift
    fn compute(&self) -> (Highlight, Highlight, u32, u32, u32, u32, Overlay) {
        let layer = self.keymap.active_layer();
        let left_entry = self.compute_entry(layer);
        let mode = self.keymap.default_layer();
        let mut left_hangul = 0u32;
        let mut right_hangul = 0u32;
        let mut left_caps = 0u32;
        let mut right_caps = 0u32;
        for i in 0..NUM_LEDS {
            let la = self.resolve(layer, LEFT_LEDS[i].row, LEFT_LEDS[i].col);
            if is_hangul_key(la) {
                left_hangul |= 1 << i;
            }
            if self.caps_lock && (is_caps_key(la) || is_hangul_key(la)) {
                left_caps |= 1 << i;
            }
            let ra = self.resolve(layer, RIGHT_LEDS[i].row + 4, RIGHT_LEDS[i].col);
            if is_hangul_key(ra) {
                right_hangul |= 1 << i;
            }
            if self.caps_lock && (is_caps_key(ra) || is_hangul_key(ra)) {
                right_caps |= 1 << i;
            }
        }
        let mods = ModState {
            ctrl: self.ctrl,
            gui: self.gui,
            alt: self.alt,
            shift: self.shift,
        };
        let state = resolve_highlight_state(layer, self.hangul_down, mods, mode);
        if state == HL_NONE {
            return (Highlight::NONE, Highlight::NONE, left_hangul, right_hangul, left_caps, right_caps, left_entry);
        }
        if matches!(state, HL_HANGUL_MAC | HL_HANGUL_WIN) {
            return (
                Highlight { state, mask: left_hangul },
                Highlight { state, mask: right_hangul },
                left_hangul,
                right_hangul,
                left_caps,
                right_caps,
                left_entry,
            );
        }
        // 지금 모드(기본 레이어)의 맥/윈 전환 키는 레이어 강조 중 깜박여 현재 모드를 알린다
        let blink_off = (Instant::now().as_millis() / MODE_BLINK_HALF_MS) % 2 == 1;
        let pick = |row: u8, col: u8| -> bool {
            if is_layer_state(state) {
                let a = self.keymap.action_at_pos(layer as usize, row, col);
                if blink_off && is_mode_key(a, mode) {
                    return false;
                }
                is_assigned(a)
            } else {
                match hid_of(self.resolve(layer, row, col)) {
                    Some(h) => is_mods_key(mods, h, mode),
                    None => false,
                }
            }
        };
        let mut left = 0u32;
        let mut right = 0u32;
        for i in 0..NUM_LEDS {
            if pick(LEFT_LEDS[i].row, LEFT_LEDS[i].col) {
                left |= 1 << i;
            }
            // 오른쪽 절반은 central 키맵에서 row 4~7
            if pick(RIGHT_LEDS[i].row + 4, RIGHT_LEDS[i].col) {
                right |= 1 << i;
            }
        }
        (
            Highlight { state, mask: left },
            Highlight { state, mask: right },
            left_hangul,
            right_hangul,
            left_caps,
            right_caps,
            left_entry,
        )
    }

    async fn on_led_indicator_event(&mut self, event: LedIndicatorEvent) {
        self.caps_lock = event.0.caps_lock();
    }

    async fn on_modifier_event(&mut self, event: ModifierEvent) {
        let m = event.modifier;
        self.shift = m.left_shift() || m.right_shift();
        self.ctrl = m.left_ctrl() || m.right_ctrl();
        self.gui = m.left_gui() || m.right_gui();
        self.alt = m.left_alt() || m.right_alt();
    }

    async fn on_keyboard_event(&mut self, event: KeyboardEvent) {
        if let KeyboardEventPos::Key(k) = event.pos
            && k.row >= 4
        {
            self.last_right_key = Instant::now();
        }
        if let KeyboardEventPos::Key(k) = event.pos
            && (k.row, k.col) == ENTRY_WDEL
        {
            self.wdel_down = event.pressed;
        }
        // central에는 오른쪽 키도 row 4~7로 들어온다 → 왼쪽(0~3)만 이쪽 LED에 반영
        if let Some(pos) = key_pos(&event)
            && pos.0 < 4
        {
            self.engine.key_pressed(pos.0, pos.1);
        }
    }

    async fn on_action_event(&mut self, event: ActionEvent) {
        // 한/영 User 키: 누르는 동안 그 키만 흰색(맥·윈 공통), 번쩍임 없음
        if matches!(event.action, Action::User(HANGUL_USER)) {
            self.hangul_down = event.keyboard_event.pressed;
            return;
        }
        if !event.keyboard_event.pressed {
            return;
        }
        let Action::User(id) = event.action else { return };
        let s = &mut self.settings;
        match id {
            0 => s.enabled = !s.enabled,
            1 => s.mode = (s.mode + 1) % MODE_COUNT,
            2 => s.mode = (s.mode + MODE_COUNT - 1) % MODE_COUNT,
            3 => s.hue = s.hue.wrapping_add(8),
            4 => s.hue = s.hue.wrapping_sub(8),
            5 => s.sat = (s.sat + 1).min(15),
            6 => s.sat = s.sat.saturating_sub(1),
            7 => s.val = step_val_up(s.val),
            8 => s.val = step_val_down(s.val),
            9 => s.speed = (s.speed + 1).min(15),
            10 => s.speed = s.speed.saturating_sub(1),
            11 => s.layer_indicator = !s.layer_indicator,
            12 => s.mode = Mode::CycleLeftRight as u8,
            _ => return,
        }
        // 조절 키를 누르면 꺼져 있어도 켜서 결과가 보이게(끄기 키 제외)
        if id != 0 {
            self.settings.enabled = true;
        }
        self.dirty_since = Some(Instant::now());
        self.send_settings();
    }

    async fn poll(&mut self) {
        if rmk::boot::is_led_off_for_bootloader() {
            let s = self.shown();
            self.engine
                .render(&s, Highlight::NONE, 0, 0, &NO_OVERLAY, true, self.mac_mode, true);
            return;
        }
        if !self.loaded {
            self.loaded = true;
            if let Some(data) = rmk::storage::read_user_data(STORAGE_SLOT).await
                && let Some(s) = Settings::from_bytes(&data)
            {
                self.settings = s;
            }
            self.mac_mode = self.keymap.default_layer() == 0;
            self.send_settings();
        }
        // 상태 변경 이벤트는 부팅 직후 구독 전에 지나갈 수 있어 매번 현재 상태를 읽는다
        let host = rmk::host::CUSTOM_VALUE.load(Ordering::Relaxed);
        let dark = is_dark(matches!(rmk::host::usb_state(), UsbState::Configured), host);
        let mac_mode = self.keymap.default_layer() == 0;
        if dark != self.dark || mac_mode != self.mac_mode {
            self.dark = dark;
            self.mac_mode = mac_mode;
            self.send_settings();
        }
        let (left, right, left_hangul, right_hangul, left_caps, right_caps, left_entry) = self.compute();
        let now = Instant::now();
        let heartbeat = now.duration_since(self.last_heartbeat) >= HEARTBEAT;
        if heartbeat {
            self.last_heartbeat = now;
            publish_event(LayerChangeEvent(self.keymap.active_layer()));
        }
        let resync = heartbeat && now.duration_since(self.last_right_key) >= RESYNC_IDLE;
        let mut resync_hangul = false;
        let mut resync_caps = false;
        let mut resync_hl = false;
        if resync {
            match self.resync_phase {
                0 => self.send_settings(),
                1 => resync_hangul = true,
                2 => resync_caps = true,
                _ => resync_hl = true,
            }
            self.resync_phase = (self.resync_phase + 1) % 4;
        }
        if resync_hangul || right_hangul != self.sent_right_hangul {
            self.send_hangul_mask(right_hangul, resync_hangul);
        }
        if resync_caps || right_caps != self.sent_right_caps {
            self.send_caps_mask(right_caps, resync_caps);
        }
        if resync_hl || right != self.sent_right {
            self.send_highlight(right, resync_hl);
        }
        if let Some(t) = self.dirty_since
            && now.duration_since(t) >= SAVE_DELAY
        {
            self.dirty_since = None;
            let _ = rmk::storage::store_user_data(STORAGE_SLOT, &self.settings.to_bytes()).await;
        }
        let s = self.shown();
        self.engine
            .render(&s, left, left_hangul, left_caps, &left_entry, true, self.mac_mode, false);
    }
}

// ---------------------------------------------------------------------------
// 오른쪽(peripheral)
// ---------------------------------------------------------------------------
#[processor(subscribe = [LayerChangeEvent, KeyboardEvent], poll_interval = 16)]
pub struct PeripheralRgb {
    engine: Engine,
    settings: Settings,
    /// macOS mode (default layer 0) received from central
    /// 왼쪽에서 수신한 맥 모드(기본 레이어 0) 여부
    mac_mode: bool,
    highlight: Highlight,
    /// 오른쪽 한/영 키 위치 마스크
    hangul_mask: u32,
    /// 오른쪽 Caps Lock 점등 마스크
    caps_mask: u32,
    /// 상태 프레임이 오기 전까지 모으는 마스크
    pending_mask: u32,
    last_seen: Option<Instant>,
    /// 이 절반의 키 눌림 상태(row 0~3)
    pressed: [[bool; 7]; 4],
    /// 뗌 신호 재전송 대기열
    resend: [Option<Resend>; MAX_RESEND],
    /// 이 절반 노브의 방향별 눌림 상태(0 = 시계, 1 = 반시계)
    enc_pressed: [bool; 2],
    /// 노브 뗌 신호 재전송 대기열(방향별 하나)
    enc_resend: [Option<EncResend>; 2],
}

#[derive(Clone, Copy)]
struct EncResend {
    id: u8,
    direction: Direction,
    released_at: Instant,
    stage: u8,
}

#[derive(Clone, Copy)]
struct Resend {
    /// 받은 이벤트의 좌표 그대로(왼쪽이 같은 키로 해석하도록)
    row: u8,
    col: u8,
    released_at: Instant,
    /// 다음에 쓸 RELEASE_RESEND 순번
    stage: u8,
}

impl PeripheralRgb {
    pub fn new(pio1: Peri<'static, PIO1>, pin: Peri<'static, PIN_10>) -> Self {
        let mut engine = Engine::new(pio1, pin, &RIGHT_LEDS);
        engine.fill((0, 0, 0));
        Self {
            engine,
            settings: Settings::DEFAULT,
            mac_mode: false,
            highlight: Highlight::NONE,
            hangul_mask: 0,
            caps_mask: 0,
            pending_mask: 0,
            last_seen: None,
            pressed: [[false; 7]; 4],
            resend: [None; MAX_RESEND],
            enc_pressed: [false; 2],
            enc_resend: [None; 2],
        }
    }

    fn schedule_resend(&mut self, row: u8, col: u8) {
        let entry = Resend {
            row,
            col,
            released_at: Instant::now(),
            stage: 0,
        };
        let slot = self
            .resend
            .iter()
            .position(|s| s.is_none_or(|r| r.row == row && r.col == col))
            .unwrap_or_else(|| {
                (0..MAX_RESEND)
                    .min_by_key(|&i| self.resend[i].map(|r| r.released_at))
                    .unwrap_or(0)
            });
        self.resend[slot] = Some(entry);
    }

    /// 아직 떼어져 있는 키만 뗌을 다시 보낸다. 그 사이 다시 눌렀으면 버린다(빠른 연타를 끊지 않게).
    /// 오른쪽은 이벤트를 순서대로 보내므로 다시 보낸 뗌이 나중 눌림을 앞지르지 않는다.
    fn resend_releases(&mut self) {
        let now = Instant::now();
        for i in 0..MAX_RESEND {
            let Some(r) = self.resend[i] else { continue };
            if self.pressed[(r.row % 4) as usize][r.col as usize] {
                self.resend[i] = None;
                continue;
            }
            if now.duration_since(r.released_at) < RELEASE_RESEND[r.stage as usize] {
                continue;
            }
            publish_event(KeyboardEvent::key(r.row, r.col, false));
            let stage = r.stage + 1;
            self.resend[i] = if (stage as usize) < RELEASE_RESEND.len() {
                Some(Resend { stage, ..r })
            } else {
                None
            };
        }
        for i in 0..2 {
            let Some(r) = self.enc_resend[i] else { continue };
            if self.enc_pressed[i] {
                self.enc_resend[i] = None;
                continue;
            }
            if now.duration_since(r.released_at) < RELEASE_RESEND[r.stage as usize] {
                continue;
            }
            publish_event(KeyboardEvent::rotary_encoder(r.id, r.direction, false));
            let stage = r.stage + 1;
            self.enc_resend[i] = if (stage as usize) < RELEASE_RESEND.len() {
                Some(EncResend { stage, ..r })
            } else {
                None
            };
        }
    }

    async fn on_layer_change_event(&mut self, event: LayerChangeEvent) {
        self.last_seen = Some(Instant::now());
        decode_split_frame(
            event.0,
            &mut self.settings,
            &mut self.mac_mode,
            &mut self.pending_mask,
            &mut self.highlight,
            &mut self.hangul_mask,
            &mut self.caps_mask,
        );
    }

    async fn on_keyboard_event(&mut self, event: KeyboardEvent) {
        // 노브: 뗌이 링크에서 유실되면 왼쪽의 휠·키가 눌린 채 남으므로 키와 같이 뗌을 다시 보낸다
        if let KeyboardEventPos::RotaryEncoder(e) = event.pos {
            let i = match e.direction {
                Direction::Clockwise => 0,
                Direction::CounterClockwise => 1,
                Direction::None => return,
            };
            if event.pressed {
                self.enc_pressed[i] = true;
            } else if self.enc_pressed[i] {
                // 이미 떼어진 노브의 뗌은 직접 다시 보낸 것이므로 다시 예약하지 않는다
                self.enc_pressed[i] = false;
                self.enc_resend[i] = Some(EncResend {
                    id: e.id,
                    direction: e.direction,
                    released_at: Instant::now(),
                    stage: 0,
                });
            }
            return;
        }
        // 절반 기준 좌표로 맞춤(peripheral 이벤트가 row_offset 4를 달고 올 수도 있어 % 4)
        let KeyboardEventPos::Key(k) = event.pos else { return };
        let (r, c) = ((k.row % 4) as usize, k.col as usize);
        if c >= 7 {
            return;
        }
        if event.pressed {
            self.pressed[r][c] = true;
            self.engine.key_pressed(r as u8, k.col);
        } else if self.pressed[r][c] {
            // 이미 떼어진 키의 뗌은 직접 다시 보낸 것이므로 다시 예약하지 않는다
            self.pressed[r][c] = false;
            self.schedule_resend(k.row, k.col);
        }
    }

    async fn poll(&mut self) {
        self.resend_releases();
        if self.last_seen.is_none() {
            self.engine.fill((0, 0, 0));
            return;
        }
        let linked = self.last_seen.is_some_and(|t| t.elapsed() < LINK_TIMEOUT);
        let s = self.settings;
        let hl = self.highlight;
        self.engine.render(
            &s,
            hl,
            self.hangul_mask,
            self.caps_mask,
            &NO_OVERLAY,
            linked,
            self.mac_mode,
            false,
        );
    }
}
