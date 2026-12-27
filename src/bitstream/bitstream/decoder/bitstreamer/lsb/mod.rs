use rawspeed_bitstream_bitstreams::bitstreams::BitOrderLSB;

use crate::bitstreamer::{
    BitStreamerBase, BitStreamerTraits, BitStreamerUseDefaultCacheFillImpl,
};

impl<ByteArray> BitStreamerTraits<ByteArray> for BitOrderLSB {
    type ByteArray = ByteArray;
}

type BitOrder = BitOrderLSB;

impl BitStreamerUseDefaultCacheFillImpl for BitOrder {}

#[cfg_attr(not(test), expect(dead_code))]
pub(super) type BitStreamerLSB<'a> = BitStreamerBase<'a, BitOrder>;

#[cfg(test)]
mod tests;
