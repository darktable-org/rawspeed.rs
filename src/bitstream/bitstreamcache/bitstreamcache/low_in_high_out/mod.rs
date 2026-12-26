use rawspeed_common_bit_manip::bit_manip::ExtractHighBits;
use rawspeed_common_bitseq::bitseq::{BitLen, BitSeq, BitSlice};
use rawspeed_common_generic_num::generic_num::common::Bitwidth;

use crate::bitstreamcache::{
    BitStreamCache, BitStreamCacheBase, BitStreamFlowTrait,
};

#[derive(Debug, Copy, Clone)]
#[non_exhaustive]
#[must_use]
pub struct BitStreamFlowLowInHighOut;

impl<T> BitStreamFlowTrait<T> for BitStreamFlowLowInHighOut
where
    BitStreamCacheBase<Self, T>: BitStreamCache,
{
    type Cache = BitStreamCacheBase<Self, T>;
}

pub type BitStreamCacheLowInHighOut<T> =
    BitStreamCacheBase<BitStreamFlowLowInHighOut, T>;

impl<T> BitStreamCache for BitStreamCacheLowInHighOut<T>
where
    T: Clone
        + Copy
        + From<u8>
        + Bitwidth
        + core::ops::Shl<u32, Output = T>
        + core::ops::BitOrAssign<T>
        + core::ops::ShlAssign<u32>
        + ExtractHighBits,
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
        // If the maximal size of the cache is BitStreamCacheBase::Size, and we
        // have fillLevel [high] bits set, how many empty [low] bits do we have?
        let vacant_bits = Self::SIZE - self.fill_level;
        assert!(vacant_bits <= Self::SIZE);
        assert!(vacant_bits != 0);
        assert!(vacant_bits >= *bits.len());
        // If we just directly 'or' these low bits into the cache right now,
        // how many unfilled bits of a gap will there be
        // in the middle of a cache?
        let empty_bits_gap = vacant_bits - *bits.len();
        assert!(empty_bits_gap <= Self::SIZE);
        if *bits.len() != 0 {
            assert!(empty_bits_gap < Self::SIZE);
            // So just shift the new bits so that there is no such gap.
            self.cache |= bits.zext() << empty_bits_gap;
        }
        self.fill_level += *bits.len();
    }

    #[inline]
    fn peek(&self, count: u32) -> BitSeq<Self::Storage> {
        assert!(count <= Self::SIZE);
        assert!(count != 0);
        assert!(count <= self.fill_level);
        let bits = self.cache.extract_high_bits(count);
        BitSeq::new(BitLen::new(count), bits).unwrap()
    }

    #[inline]
    fn skip(&mut self, count: u32) {
        // `count` *could* be larger than `MaxGetBits`.
        // `count` could be zero.
        assert!(count <= Self::SIZE);
        assert!(count <= self.fill_level);
        self.fill_level -= count;
        self.cache <<= count;
    }
}

impl<T> Default for BitStreamCacheLowInHighOut<T>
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
