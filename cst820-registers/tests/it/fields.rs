//! Exhaustive checks of the field types and of the register layout.

use cst820_registers::{Gesture, RegisterAddress, SleepMode, TouchEvent, XposH};

/// Checks that every byte decodes into a gesture, and that a known gesture encodes to the byte.
#[test]
fn gestures_decode_every_byte() {
    for byte in u8::MIN..=u8::MAX {
        let gesture = Gesture::from_bits(byte);

        if gesture == Gesture::Unknown {
            assert_eq!(gesture.into_bits(), 0xFF);
        } else {
            assert_eq!(gesture.into_bits(), byte);
        }
    }
}

/// Checks that the touch event uses the two lowest bits only.
#[test]
fn touch_events_use_two_bits() {
    for byte in u8::MIN..=u8::MAX {
        assert_eq!(TouchEvent::from_bits(byte).into_bits(), byte & 0b11);
    }
}

/// Checks the register addresses and the bits of the registers with fields.
#[test]
fn layout() {
    assert_eq!(RegisterAddress::GESTURE_ID.addr(), 0x01);
    assert_eq!(RegisterAddress::SLEEP_MODE.addr(), 0xE5);
    assert_eq!(u8::from(SleepMode::deep_sleep()), SleepMode::DEEP_SLEEP);
    assert_eq!(XposH::from(0x81).event(), TouchEvent::Contact);
}
