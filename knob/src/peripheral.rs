#![no_main]
#![no_std]

mod rgb_status;

use rmk::macros::rmk_peripheral;

#[rmk_peripheral(id = 0)]
mod keyboard_central {
    #[register_processor(poll)]
    fn rgb_status() -> crate::rgb_status::PeripheralRgb {
        crate::rgb_status::PeripheralRgb::new(p.PIO1, p.PIN_10)
    }
}
