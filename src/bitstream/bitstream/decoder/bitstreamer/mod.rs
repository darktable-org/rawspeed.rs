use rawspeed_bitstream_bitstreambytesequencereader::bitstreambytesequencereader::{BitStreamByteSequenceDefaultReader, BitStreamByteSequenceRead, BitStreamByteSequenceRewind};
use rawspeed_bitstream_bitstreamcache::bitstreamcache::{BitStreamCache, BitStreamFlowTrait};
use rawspeed_bitstream_bitstreamposition::bitstreamposition::BitstreamPosition;
use rawspeed_bitstream_bitstreams::bitstreams::{
    BitOrderTrait, BitStreamTraits,
};
use rawspeed_bitstream_bitstreamslice::bitstreamslice::BitStreamSlice;
use rawspeed_common_bitseq::bitseq::{BitSeq, BitLen, BitSlice, Promote};
use rawspeed_common_generic_num::generic_num::bit_transmutation::ConcatBytesNe;
use rawspeed_memory_endianness::endianness::{SwapBytes, get_host_endianness};

pub trait BitStreamerTraits<ByteArray> {
    type ByteArray;
}

pub trait BitStreamerDefaultCacheFillImpl<BitOrder, ByteArray>
where
    BitOrder: BitStreamerTraits<ByteArray>,
{
    fn fill_cache_impl(
        &mut self,
        input: <BitOrder as BitStreamerTraits<ByteArray>>::ByteArray,
    ) -> usize;
}

pub trait BitStreamerUseDefaultCacheFillImpl {}

pub trait BitStreamerCacheFillImpl<BitOrder, ByteArray>
where
    BitOrder: BitStreamerTraits<ByteArray>,
{
    fn fill_cache_impl(
        &mut self,
        input: <BitOrder as BitStreamerTraits<ByteArray>>::ByteArray,
    ) -> usize;
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
#[must_use]
pub struct BitStreamerBase<
    'a,
    BitOrder,
    ByteArray = [u8; 4],
    R = BitStreamByteSequenceDefaultReader<
        'a,
        BitOrder,
        <BitOrder as BitStreamerTraits<ByteArray>>::ByteArray,
    >,
> where
    BitOrder: Clone + Copy + BitOrderTrait + BitStreamTraits,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache:
        core::fmt::Debug + Clone + Copy,
{
    reader: R,
    cache:
        <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache,
    _phantom_data: core::marker::PhantomData<BitOrder>,
    _phantom_data2: core::marker::PhantomData<ByteArray>,
    _lifetime_phantom_data: core::marker::PhantomData<&'a u8>,
}

impl<BitOrder, R, ByteArray> BitStreamerDefaultCacheFillImpl<BitOrder, ByteArray>
    for BitStreamerBase<'_, BitOrder, ByteArray, R>
where
    BitOrder: Clone
        + Copy
        + BitOrderTrait
        + BitStreamTraits
        + BitStreamerTraits<ByteArray>,
        <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64> + BitStreamFlowTrait<<<BitOrder as BitStreamerTraits<ByteArray>>::ByteArray as ConcatBytesNe>::Output>,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache: core::fmt::Debug + Clone + Copy + BitStreamCache,
    <BitOrder as BitStreamerTraits<ByteArray>>::ByteArray: core::ops::Index<core::range::RangeFull, Output = [u8]> + ConcatBytesNe,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<<<BitOrder as BitStreamerTraits<ByteArray>>::ByteArray as ConcatBytesNe>::Output>>::Cache: Default + BitStreamCache,
    for<'a><BitOrder as BitStreamTraits>::MCUByteArrayType: TryFrom<&'a [u8]>  + ConcatBytesNe,
    for<'a><<BitOrder as BitStreamTraits>::MCUByteArrayType as TryFrom<&'a [u8]>>::Error: core::fmt::Debug,
    <<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output: SwapBytes,
    <<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<<<BitOrder as BitStreamerTraits<ByteArray>>::ByteArray as ConcatBytesNe>::Output>>::Cache as BitStreamCache>::Storage: From<<<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output>,
    BitSeq<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<<<BitOrder as BitStreamerTraits<ByteArray>>::ByteArray as ConcatBytesNe>::Output>>::Cache as BitStreamCache>::Storage>: BitSlice<Storage = <<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<<<BitOrder as BitStreamerTraits<ByteArray>>::ByteArray as ConcatBytesNe>::Output>>::Cache as BitStreamCache>::Storage> + Promote<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage>,
{
    #[inline]
    fn fill_cache_impl(
        &mut self,
        input: <BitOrder as BitStreamerTraits<ByteArray>>::ByteArray,
    ) -> usize where {
        let mut cache: <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait< <<BitOrder as BitStreamerTraits<ByteArray>>::ByteArray as ConcatBytesNe>::Output >>::Cache = Default::default();
        let chunks =
            input[..].chunks_exact(size_of::<
                <BitOrder as BitStreamTraits>::MCUByteArrayType,
            >());
        assert!(chunks.remainder().is_empty());
        for chunk in chunks
            .map(|chunk| {
                <BitOrder as BitStreamTraits>::MCUByteArrayType::try_from(chunk)
                    .unwrap()
            })
            .map(ConcatBytesNe::concat_bytes_ne)
            .map(|chunk| {
                chunk.get_byte_swapped(
                    BitOrder::CHUNK_ENDIANNESS != get_host_endianness(),
                )
            })
        {
            let bits_per_mcu = 8 * size_of_val(&chunk);
            let bits_per_mcu = bits_per_mcu.try_into().unwrap();
            let bits = BitSeq::new(BitLen::new(bits_per_mcu), chunk.into())
                .unwrap();
            cache.push(bits);
        }
        let cache = cache.peek(cache.size());
        self.cache.push(cache.promote());
        input[..].len()
    }
}

impl<BitOrder, R, ByteArray> BitStreamerCacheFillImpl<BitOrder, ByteArray>
    for BitStreamerBase<'_, BitOrder, ByteArray, R>
where
    BitOrder: Clone
        + Copy
        + BitOrderTrait
        + BitStreamTraits
        + BitStreamerTraits<ByteArray>
        + BitStreamerUseDefaultCacheFillImpl,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache:
        core::fmt::Debug + Clone + Copy,
    Self: BitStreamerDefaultCacheFillImpl<BitOrder, ByteArray>,
{
    #[inline]
    fn fill_cache_impl(
        &mut self,
        input: <BitOrder as BitStreamerTraits<ByteArray>>::ByteArray,
    ) -> usize {
        BitStreamerDefaultCacheFillImpl::fill_cache_impl(self, input)
    }
}

impl<BitOrder, R, ByteArray> BitStreamerBase<'_, BitOrder, ByteArray, R>
where
    BitOrder: Clone
        + Copy
        + BitOrderTrait
        + BitStreamTraits
        + BitStreamerTraits<ByteArray>,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache:
        core::fmt::Debug + Clone + Copy + Default + BitStreamCache,
{
    #[inline]
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            cache: Default::default(),
            _phantom_data: core::marker::PhantomData,
            _phantom_data2: core::marker::PhantomData,
            _lifetime_phantom_data: core::marker::PhantomData,
        }
    }

    #[inline]
    #[expect(clippy::needless_pass_by_value)]
    pub fn new_with_position(
        reader: R,
        pos: BitstreamPosition<BitOrder>,
    ) -> Result<Self, &'static str>
    where
        R: BitStreamByteSequenceRead + BitStreamByteSequenceRewind,
        Self: BitStream,
    {
        let mut reader = reader.rewind();
        reader.mark_num_bytes_as_consumed(pos.mcu_index());
        let mut bs = Self::new(reader);
        if pos.bit_index() != 0 {
            bs.fill(pos.bit_index())?;
            bs.skip_bits_no_fill(pos.bit_index());
        }
        Ok(bs)
    }

    #[inline]
    pub fn get_bitstream_position(&self) -> BitstreamPosition<BitOrder>
    where
        R: BitStreamByteSequenceRead,
    {
        let div_ceil_ = |divident: usize, divisor: usize| {
            assert_ne!(divisor, 0);
            let quot_ceil = divident.div_ceil(divisor);
            let rounded_divident = quot_ceil.checked_mul(divisor).unwrap();
            let bias = rounded_divident.checked_sub(divident).unwrap();
            (quot_ceil, bias)
        };

        const { assert!(BitOrder::FIXED_SIZE_CHUNKS) };

        let bytes_per_mcu =
            size_of::<<BitOrder as BitStreamTraits>::MCUByteArrayType>();
        let bits_per_mcu = 8 * bytes_per_mcu;
        let next_load_pos = self.reader.get_pos();
        let num_bits_in_cache = self.cache.fill_level();
        let num_bits_in_cache = usize::try_from(num_bits_in_cache).unwrap();
        let (num_mcus_in_cache, num_skipped_bits) =
            div_ceil_(num_bits_in_cache, bits_per_mcu);
        let num_bytes_in_cache =
            num_mcus_in_cache.checked_mul(bytes_per_mcu).unwrap();
        let closest_prev_load_pos =
            next_load_pos.checked_sub(num_bytes_in_cache).unwrap();
        let num_skipped_bits = num_skipped_bits.try_into().unwrap();
        BitstreamPosition::new(closest_prev_load_pos, num_skipped_bits)
    }
}

impl<'a, BitOrder, ByteArray, R> From<BitStreamSlice<'a, BitOrder>>
    for BitStreamerBase<'a, BitOrder, ByteArray, R>
where
    BitOrder: Clone
        + Copy
        + BitOrderTrait
        + BitStreamTraits
        + BitStreamerTraits<ByteArray>,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache:
        core::fmt::Debug + Clone + Copy + Default + BitStreamCache,
    R: From<BitStreamSlice<'a, BitOrder>>,
{
    #[inline]
    fn from(value: BitStreamSlice<'a, BitOrder>) -> Self {
        Self::new(value.into())
    }
}

impl<'a, BitOrder, ByteArray, R> TryFrom<&'a [u8]>
    for BitStreamerBase<'a, BitOrder, ByteArray, R>
where
    BitOrder: Clone
        + Copy
        + BitOrderTrait
        + BitStreamTraits
        + BitStreamerTraits<ByteArray>,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache:
        core::fmt::Debug + Clone + Copy + Default + BitStreamCache,
    R: TryFrom<&'a [u8]>,
{
    type Error = <R as TryFrom<&'a [u8]>>::Error;

    #[inline]
    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> {
        let reader = R::try_from(value)?;
        Ok(Self::new(reader))
    }
}

pub trait BitStream
where
    // Self::T: BitSeqConstraints,
    Self::T: core::fmt::Debug,
{
    type T;

    fn fill(&mut self, nbits: u32) -> Result<(), &'static str>;

    fn peek_bits_no_fill(&mut self, nbits: u32) -> BitSeq<Self::T>;

    fn skip_bits_no_fill(&mut self, nbits: u32);
}

impl<BitOrder, R, ByteArray> BitStream for BitStreamerBase<'_, BitOrder, ByteArray, R>
where
    BitOrder: Clone
        + Copy
        + BitOrderTrait
        + BitStreamTraits
        + BitStreamerTraits<ByteArray>,
    R: BitStreamByteSequenceRead<ByteArray = <BitOrder as BitStreamerTraits<ByteArray>>::ByteArray, Error = &'static str>,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache: core::fmt::Debug + Clone + Copy +BitStreamCache,
    for<'a> <BitOrder as BitStreamerTraits<ByteArray>>::ByteArray: Default
        + core::ops::IndexMut<core::range::RangeFull, Output = [u8]>
        + TryFrom<&'a [u8]>,
    for<'a> <<BitOrder as BitStreamerTraits<ByteArray>>::ByteArray as TryFrom<&'a [u8]>>::Error: core::fmt::Debug,
    Self: BitStreamerCacheFillImpl<BitOrder, ByteArray>,
    // <<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage: BitSeqConstraints,
    <<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage: core::fmt::Debug,
{
    type T = <<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage;

    #[inline]
    fn fill(&mut self, nbits: u32) -> Result<(), &'static str> {
        assert!(nbits != 0);

        if self.cache.fill_level() >= nbits {
            return Ok(());
        }

        let input = self.reader.peek_input()?;
        let num_bytes = BitStreamerCacheFillImpl::fill_cache_impl(self, input);
        self.reader.mark_num_bytes_as_consumed(num_bytes);
        Ok(())
    }

    #[inline]
    fn peek_bits_no_fill(
        &mut self,
        nbits: u32,
    ) -> BitSeq<Self::T>
    {
        self.cache.peek(nbits)
    }

    #[inline]
    fn skip_bits_no_fill(&mut self, nbits: u32) {
        self.cache.skip(nbits);
    }
}

mod jpeg;
mod lsb;
mod msb;
mod msb16;
mod msb32;

#[cfg(test)]
mod tests;
