# 원저작자·외부 구성 요소

이 저장소는 [RMK](https://github.com/rmk-rs/rmk) 기반 파생 펌웨어이며, `MIT OR Apache-2.0` 이중 라이선스를 따릅니다([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)). 아래 구성 요소의 저작권은 각 원저작자에게 있습니다.
이 저장소에서 새로 쓰거나 고친 부분: Copyright (c) 2026 dogakey, MIT OR Apache-2.0.

| 경로 | 출처 | 라이선스 |
|---|---|---|
| `rmk/` (저장소에 없음, `scripts/setup.sh`가 받음) | Haobo Gu 외 [`rmk-rs/rmk`](https://github.com/rmk-rs/rmk) 커밋 `e90ceaf7` | MIT OR Apache-2.0 |
| `rmk-patch/0001-corne-34key.patch` | 이 저장소 (`rmk-rs/rmk` 커밋 `e90ceaf7` 대비 패치) | MIT OR Apache-2.0 |
| `embassy-rp-0.10.0/` (저장소에 없음, `scripts/setup.sh`가 받음) | Embassy project contributors [`embassy-rs/embassy`](https://github.com/embassy-rs/embassy) `embassy-rp` 0.10.0 (crates.io) | MIT OR Apache-2.0 |
| `embassy-rp-patch/0001-usb-remote-wakeup.patch` | 이 저장소 (`embassy-rp` 0.10.0 대비 패치, RP2040 USB 원격 깨우기) | MIT OR Apache-2.0 |
| `regular/`, `knob/` (`Cargo.toml`, `build.rs`, `memory.x`, `Makefile.toml`, `.cargo/config.toml`, `src/peripheral.rs`) | `rmk-rs/rmk` RP2040 스플릿 예제 기반, Corne v4 설정·조명 프로세서 추가 | MIT OR Apache-2.0 |
| `regular/keyboard.toml`, `knob/keyboard.toml`, `vial.json` | 핀맵 참고: foostan `crkbd` rev4.1(`vial-qmk/keyboards/crkbd/rev4_1`), 키맵·설정: 이 저장소 | MIT OR Apache-2.0 |
| `regular/src/rgb_status.rs`, `knob/src/rgb_status.rs`, `src/central.rs` | 이 저장소 (WS2812 PIO 프로그램은 `embassy-rp` `pio_programs::ws2812` 참고) | MIT OR Apache-2.0 |

## 상표

Corne(crkbd)은 foostan의 설계이며, 이 저장소는 원설계자·판매사와 관계가 없습니다. USB VID/PID(`0x4653`/`0x0004`)는 foostan `crkbd/rev4_1`과 같은 값으로, 기존 Vial 호환성을 위해 그대로 두었습니다.
