//! The test sequence counter (TSC, UI16) of C_TS_TA_1 is sent least significant octet first.
use iec60870_5::types::{DataBuffer, datatype::C_TS_TA_1};

#[test]
fn tsc_decodes_least_significant_octet_first() {
    let mut buf = DataBuffer::default();
    buf[0] = 0x34;
    buf[1] = 0x12;
    assert_eq!(C_TS_TA_1::from(buf).tsc, 0x1234);
}

#[test]
fn tsc_encodes_least_significant_octet_first() {
    let data = C_TS_TA_1 {
        tsc: 0x1234,
        ..C_TS_TA_1::default()
    };
    let buf = DataBuffer::from(data);
    assert_eq!(buf[..2], [0x34, 0x12]);
}
