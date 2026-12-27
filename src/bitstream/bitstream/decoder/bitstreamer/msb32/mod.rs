use rawspeed_bitstream_bitstreams::bitstreams::BitOrderMSB32;

use crate::bitstreamer::{
    BitStreamerBase, BitStreamerTraits, BitStreamerUseDefaultCacheFillImpl,
};

impl<ByteArray> BitStreamerTraits<ByteArray> for BitOrderMSB32 {
    type ByteArray = ByteArray;
}

type BitOrder = BitOrderMSB32;

impl BitStreamerUseDefaultCacheFillImpl for BitOrder {}

#[cfg_attr(not(test), expect(dead_code))]
pub(super) type BitStreamerMSB32<'a> = BitStreamerBase<'a, BitOrder>;

#[cfg(test)]
mod tests;
