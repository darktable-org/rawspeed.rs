use rawspeed_bitstream_bitstreams::bitstreams::BitOrderMSB16;

use crate::bitstreamer::{
    BitStreamerBase, BitStreamerTraits, BitStreamerUseDefaultCacheFillImpl,
};

impl<ByteArray> BitStreamerTraits<ByteArray> for BitOrderMSB16 {
    type ByteArray = ByteArray;
}

type BitOrder = BitOrderMSB16;

impl BitStreamerUseDefaultCacheFillImpl for BitOrder {}

#[cfg_attr(not(test), expect(dead_code))]
pub(super) type BitStreamerMSB16<'a> = BitStreamerBase<'a, BitOrder>;

#[cfg(test)]
mod tests;
