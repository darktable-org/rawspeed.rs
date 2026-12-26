#[derive(Debug, Copy, Clone, PartialEq)]
#[non_exhaustive]
pub enum BitStreamFlow {
    LowInHighOut,
    HighInLowOut,
}

pub trait BitStreamFlowTrait<T> {
    type Cache;
}

pub trait BitStreamCache {
    type Storage;

    #[must_use]
    fn new() -> Self;

    fn size(&self) -> u32;
    fn fill_level(&self) -> u32;

    fn push(&mut self, bits: BitSeq<Self::Storage>);
    fn peek(&self, count: u32) -> BitSeq<Self::Storage>;
    fn skip(&mut self, count: u32);
}

#[derive(Debug, Copy, Clone)]
#[non_exhaustive]
#[must_use]
pub struct BitStreamCacheBase<F, T> {
    // The actual bits stored in the cache
    cache: T,

    // Bits left in cache
    fill_level: u32,

    _phantom_data_f: core::marker::PhantomData<F>,
    _phantom_data_t: core::marker::PhantomData<T>,
}

impl<F, T> BitStreamCacheBase<F, T>
where
    T: Bitwidth,
{
    // Width of cache, in bits
    pub const SIZE: u32 = <T as Bitwidth>::BITWIDTH;
}

mod high_in_low_out;
mod low_in_high_out;

pub use high_in_low_out::{
    BitStreamCacheHighInLowOut, BitStreamFlowHighInLowOut,
};
pub use low_in_high_out::{
    BitStreamCacheLowInHighOut, BitStreamFlowLowInHighOut,
};
use rawspeed_common_bitseq::bitseq::BitSeq;
use rawspeed_common_generic_num::generic_num::common::Bitwidth;
