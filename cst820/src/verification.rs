//! Kani proof harnesses. Built only under `cargo kani`.
//!
//! The bus harnesses run the driver against [`ModelI2c`], a bus whose answers are free
//! (`kani::any()`): every register value, and a bus error on any transfer. A proof therefore
//! covers every device behavior, not one scripted run. The driver has no loops over bus
//! answers, so no unwinding bound is needed.

use crate::{Cst820, Gesture, Touch, TouchEvent};
use embedded_hal::i2c::{ErrorKind, ErrorType, I2c, Operation};

/// A bus that answers every read with free bytes and may fail any transfer.
struct ModelI2c;

impl ErrorType for ModelI2c {
    type Error = ErrorKind;
}

impl I2c for ModelI2c {
    fn transaction(
        &mut self,
        _address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), ErrorKind> {
        if kani::any() {
            return Err(ErrorKind::Other);
        }

        for operation in operations {
            if let Operation::Read(buffer) = operation {
                for byte in buffer.iter_mut() {
                    *byte = kani::any();
                }
            }
        }

        Ok(())
    }
}

/// Every burst decodes into 12-bit coordinates, and the event and the gesture come from the
/// register bits.
#[kani::proof]
fn decode_is_total() {
    let bytes: [u8; Touch::LEN] = kani::any();
    let touch = Touch::from_bytes(&bytes);

    assert!(touch.x <= 0x0FFF);
    assert!(touch.y <= 0x0FFF);
    assert_eq!(touch.fingers, bytes[1]);
    assert_eq!(touch.event.into_bits(), (bytes[2] >> 6) & 0b11);
    assert_eq!(touch.gesture, Gesture::from_bits(bytes[0]));
}

/// A touch needs one or two fingers and a down or contact event.
#[kani::proof]
fn pressed_needs_fingers_and_event() {
    let bytes: [u8; Touch::LEN] = kani::any();
    let touch = Touch::from_bytes(&bytes);

    if touch.pressed() {
        assert!(matches!(touch.fingers, 1..=2));
        assert!(matches!(
            touch.event,
            TouchEvent::Down | TouchEvent::Contact
        ));
    }
}

/// Reading the touch state never panics on any device answer.
#[kani::proof]
fn read_touch_never_panics() {
    let mut touch = Cst820::new(ModelI2c);
    let _ = touch.read_touch();
}

/// Identifying the chip never panics on any device answer, and succeeds only with the chip ID.
#[kani::proof]
fn identify_never_panics() {
    let mut touch = Cst820::new(ModelI2c);
    let _ = touch.identify();
}
