//! Fuzzes the driver against the model with an arbitrary script of touches and bus calls.
//!
//! The first six input bytes also go through the burst decoder as raw registers. The driver
//! must never panic, must report 12-bit coordinates, and must count a touch only for a
//! plausible finger count together with a down or contact event.

#![no_main]

use core::cell::RefCell;
use cst820::{Cst820, Gesture, Touch, TouchEvent};
use cst820_sim::{Cst820Model, FakeI2c};
use libfuzzer_sys::fuzz_target;

/// Checks the decode rules for raw register contents.
fn check_decode(bytes: &[u8]) {
    let Some(&burst) = bytes.first_chunk::<6>() else {
        return;
    };
    let touch = Touch::from_bytes(&burst);

    assert!(touch.x <= 0x0FFF);
    assert!(touch.y <= 0x0FFF);
    assert_eq!(
        touch.pressed(),
        matches!(touch.fingers, 1..=2)
            && matches!(touch.event, TouchEvent::Down | TouchEvent::Contact)
    );
}

/// Runs one scripted step: each opcode byte is followed by up to four argument bytes.
fn step(model: &RefCell<Cst820Model>, driver: &mut Cst820<FakeI2c<'_>>, opcode: u8, args: [u8; 4]) {
    let [x_high, x_low, y_high, y_low] = args;
    let x = u16::from_be_bytes([x_high, x_low]);
    let y = u16::from_be_bytes([y_high, y_low]);

    match opcode % 8 {
        0 => {
            model.borrow_mut().touch(x, y);
        }
        1 => {
            model.borrow_mut().release();
        }
        2 => {
            model.borrow_mut().gesture(Gesture::from_bits(x_high));
        }
        3 => model.borrow_mut().tick(u32::from(x) * 16),
        4 => {
            let _ = driver.set_auto_sleep(if x_high == 0 { None } else { Some(x_low) });
        }
        5 => {
            let _ = driver.identify();
        }
        6 => model.borrow_mut().reset(),
        _ => {
            if let Ok(touch) = driver.read_touch() {
                assert!(touch.x <= 0x0FFF && touch.y <= 0x0FFF);
            }
        }
    }
}

fuzz_target!(|bytes: &[u8]| {
    check_decode(bytes);

    let model = RefCell::new(Cst820Model::new());
    let mut driver = Cst820::new(FakeI2c::new(&model));
    for chunk in bytes.chunks(5) {
        let mut args = [0; 4];
        for (slot, &byte) in args.iter_mut().zip(chunk.iter().skip(1)) {
            *slot = byte;
        }

        step(&model, &mut driver, chunk[0], args);
    }
});
