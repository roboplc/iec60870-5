//! The double command state is the two least significant bits of the DCO
//! (IEC 60870-5-101:2003, 7.2.6): 1 OFF, 2 ON.
use iec60870_5::types::datatype::{DCO, DPI};

#[test]
fn dcs_is_two_bits() {
    assert_eq!(DCO::from(0b0000_0001).dcs, DPI::Off);
    assert_eq!(DCO::from(0b0000_0010).dcs, DPI::On);
    assert_eq!(DCO::from(0b0000_0000).dcs, DPI::Indeterminate0);
    assert_eq!(DCO::from(0b0000_0011).dcs, DPI::Indeterminate3);
    // select, long pulse, ON
    assert_eq!(DCO::from(0b1000_1010).dcs, DPI::On);
}

#[test]
fn dco_round_trips() {
    for value in [0x01u8, 0x02, 0x81, 0x82, 0x0a, 0x8e] {
        assert_eq!(u8::from(DCO::from(value)), value, "DCO {value:#04x}");
    }
}
