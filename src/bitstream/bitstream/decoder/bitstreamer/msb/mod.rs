use rawspeed_bitstream_bitstreams::bitstreams::BitOrderMSB;

use crate::bitstreamer::{
    BitStreamerBase, BitStreamerTraits, BitStreamerUseDefaultCacheFillImpl,
};

impl<ByteArray> BitStreamerTraits<ByteArray> for BitOrderMSB {
    type ByteArray = ByteArray;
}

type BitOrder = BitOrderMSB;

impl BitStreamerUseDefaultCacheFillImpl for BitOrder {}

#[cfg_attr(not(test), expect(dead_code))]
pub(super) type BitStreamerMSB<'a> = BitStreamerBase<'a, BitOrder>;

#[cfg(test)]
mod tests;
