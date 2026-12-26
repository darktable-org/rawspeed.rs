use rawspeed_common_bit_manip::bit_manip::ExtractLowBits;
use rawspeed_common_bitseq::bitseq::{BitLen, BitSeq, BitSlice};
use rawspeed_common_generic_num::generic_num::common::Bitwidth;

use crate::bitstreamcache::{
    BitStreamCache, BitStreamCacheBase, BitStreamFlowTrait,
};

#[derive(Debug, Copy, Clone)]
#[non_exhaustive]
#[must_use]
pub struct BitStreamFlowHighInLowOut;

impl<T> BitStreamFlowTrait<T> for BitStreamFlowHighInLowOut
where
    BitStreamCacheBase<Self, T>: BitStreamCache,
{
    type Cache = BitStreamCacheBase<Self, T>;
}

pub type BitStreamCacheHighInLowOut<T> =
    BitStreamCacheBase<BitStreamFlowHighInLowOut, T>;

impl<T> BitStreamCache for BitStreamCacheHighInLowOut<T>
where
    T: Clone
        + Copy
        + From<u8>
        + Bitwidth
        + core::ops::Shl<u32, Output = T>
        + core::ops::BitOrAssign<T>
        + core::ops::ShrAssign<u32>
        + ExtractLowBits,
    BitSeq<T>: BitSlice<Storage = T>,
{
    type Storage = T;

    #[inline]
    fn new() -> Self {
        Self {
            cache: 0.into(),
            fill_level: 0,
            _phantom_data_f: core::marker::PhantomData,
            _phantom_data_t: core::marker::PhantomData,
        }
    }

    #[inline]
    fn size(&self) -> u32 {
        Self::SIZE
    }

    #[inline]
    fn fill_level(&self) -> u32 {
        self.fill_level
    }

    #[inline]
    fn push(&mut self, bits: BitSeq<Self::Storage>) {
        // NOTE: `count`` may be zero!
        assert!(*bits.len() + self.fill_level <= Self::SIZE);
        self.cache |= bits.zext() << self.fill_level();
        self.fill_level += *bits.len();
    }

    #[inline]
    fn peek(&self, count: u32) -> BitSeq<Self::Storage> {
        assert!(count <= Self::SIZE);
        assert!(count != 0);
        assert!(count <= self.fill_level);
        let bits = self.cache.extract_low_bits(count);
        BitSeq::new(BitLen::new(count), bits).unwrap()
    }

    #[inline]
    fn skip(&mut self, count: u32) {
        // `count` *could* be larger than `MaxGetBits`.
        // `count` could be zero.
        assert!(count <= Self::SIZE);
        assert!(count <= self.fill_level);
        self.fill_level -= count;
        self.cache >>= count;
    }
}

impl<T> Default for BitStreamCacheHighInLowOut<T>
where
    Self: BitStreamCache,
{
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
