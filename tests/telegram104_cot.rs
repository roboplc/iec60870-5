//! Bit 8 of the cause of transmission is T (test), bit 7 is P/N (IEC 60870-5-101:2003, 7.2.3).
use iec60870_5::telegram104::Telegram104;

// I-frame with C_SC_NA_1 (45), one object at address 999, the cause of transmission octet given.
fn frame(cot: u8) -> Vec<u8> {
    vec![
        0x68, 0x0e, 0, 0, 0, 0, 0x2d, 0x01, cot, 0, 0x01, 0, 0xe7, 0x03, 0, 0x81,
    ]
}

fn decode(cot: u8) -> (bool, bool) {
    let Telegram104::I(i) = Telegram104::read(frame(cot).as_slice()).unwrap() else {
        panic!("not an I-frame");
    };
    (i.is_test(), i.is_negative())
}

#[test]
fn negative_confirmation_is_negative_not_test() {
    // activation confirmation (7) with P/N set
    assert_eq!(decode(0x47), (false, true));
}

#[test]
fn test_bit_is_test_not_negative() {
    assert_eq!(decode(0x87), (true, false));
}

#[test]
fn both_bits() {
    assert_eq!(decode(0xc7), (true, true));
    assert_eq!(decode(0x07), (false, false));
}

#[test]
fn decoded_frame_encodes_to_the_same_octets() {
    for cot in [0x07, 0x47, 0x87, 0xc7] {
        let telegram = Telegram104::read(frame(cot).as_slice()).unwrap();
        let mut out = Vec::new();
        telegram.write(&mut out).unwrap();
        assert_eq!(out, frame(cot), "cause of transmission octet {cot:#04x}");
    }
}
