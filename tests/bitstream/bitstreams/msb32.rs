use rawspeed_bitstream_bitstreams::bitstreams::{
    BitOrderMSB32, BitStreamTraits,
};

use crate::derive_mcu_bytesize::derive_mcu_bytesize;

#[test]
fn mcu_size_test() {
    type BitOrder = BitOrderMSB32;
    let mcu_size = derive_mcu_bytesize::<BitOrder>();
    assert_eq!(
        mcu_size,
        size_of::<<BitOrder as BitStreamTraits>::MCUByteArrayType>()
    );
}
