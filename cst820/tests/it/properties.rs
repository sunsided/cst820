//! Property tests of the touch path: the burst decode for every register content, and the
//! round trip from the model through the bus and the driver.

use core::cell::RefCell;
use cst820::{Cst820, Touch, TouchEvent};
use cst820_sim::{Cst820Model, FakeI2c};
use proptest::prelude::*;

proptest! {
    /// Every burst decodes into 12-bit coordinates, and a touch needs a plausible finger
    /// count and a down or contact event.
    #[test]
    fn burst_decodes_without_panic(bytes in any::<[u8; 6]>()) {
        let touch = Touch::from_bytes(&bytes);

        prop_assert!(touch.x <= 0x0FFF);
        prop_assert!(touch.y <= 0x0FFF);
        prop_assert_eq!(touch.fingers, bytes[1]);
        prop_assert_eq!(
            touch.pressed(),
            matches!(bytes[1], 1..=2)
                && matches!(touch.event, TouchEvent::Down | TouchEvent::Contact)
        );
    }

    /// A touch that the model holds comes back through the bus with its 12-bit coordinates.
    #[test]
    fn model_touch_round_trips(x in any::<u16>(), y in any::<u16>()) {
        let model = RefCell::new(Cst820Model::new());
        let mut driver = Cst820::new(FakeI2c::new(&model));

        model.borrow_mut().touch(x, y);
        let touch = driver.read_touch().unwrap();

        prop_assert_eq!((touch.x, touch.y), (x & 0x0FFF, y & 0x0FFF));
        prop_assert!(touch.pressed());
    }
}
