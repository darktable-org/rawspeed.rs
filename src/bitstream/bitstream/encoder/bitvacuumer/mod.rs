#[cfg(target_endian = "little")]
use rawspeed_bitstream_bitstreamcache::bitstreamcache::BitStreamCacheHighInLowOut;
#[cfg(not(target_endian = "little"))]
use rawspeed_bitstream_bitstreamcache::bitstreamcache::BitStreamCacheLowInHighOut;
use rawspeed_bitstream_bitstreamcache::bitstreamcache::{
    BitStreamCache, BitStreamFlowTrait,
};
use rawspeed_bitstream_bitstreams::bitstreams::{
    BitOrderTrait, BitStreamTraits,
};
use rawspeed_common_bitseq::bitseq::{BitLen, BitSeq, BitSlice};
use rawspeed_common_exact_ops::exact_ops::div::CheckedDivExact;
use rawspeed_common_generic_num::generic_num::{
    bit_transmutation::{ConcatBytesNe, ToNeBytes},
    common::Bitwidth,
};
use rawspeed_memory_endianness::endianness::{SwapBytes, get_host_endianness};

pub trait AsSlice {
    type EltType;
    #[must_use]
    fn as_slice(&self) -> &[Self::EltType];
}

impl<T, const N: usize> AsSlice for [T; N] {
    type EltType = T;

    #[inline]
    fn as_slice(&self) -> &[Self::EltType] {
        self.as_slice()
    }
}

pub trait BitVacuumer {}

pub trait BitVacuumerDefaultDrainImpl<BitOrder, CacheStorage> {
    fn drain_impl(&mut self) -> std::io::Result<()>;
}

pub trait BitVacuumerDrainImpl<BitOrder, CacheStorage> {
    fn drain_impl(&mut self) -> std::io::Result<()>;
}

pub trait BitVacuumerUseDefaultDrainImpl {}

#[derive(Debug)]
#[non_exhaustive]
#[must_use]
pub struct BitVacuumerBase<'a, BitOrder, W>
where
    BitOrder: BitOrderTrait + BitStreamTraits,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache:
        core::fmt::Debug + BitStreamCache,
    W: std::io::Write,
{
    cache:
        <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache,
    writer: &'a mut W,
    _phantom_data: core::marker::PhantomData<BitOrder>,
}

#[cfg(target_endian = "little")]
type NativeBitStreamCache<CacheStorage> =
    BitStreamCacheHighInLowOut<CacheStorage>;
#[cfg(not(target_endian = "little"))]
type NativeBitStreamCache<CacheStorage> =
    BitStreamCacheLowInHighOut<CacheStorage>;

impl<BitOrder, W, CacheStorage> BitVacuumerDefaultDrainImpl<BitOrder, CacheStorage> for BitVacuumerBase<'_, BitOrder, W>
where
    BitOrder: BitOrderTrait + BitStreamTraits,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    W: std::io::Write,
    BitOrder::MCUByteArrayType: ConcatBytesNe,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache: core::fmt::Debug + BitStreamCache,
    <BitOrder::MCUByteArrayType as ConcatBytesNe>::Output: Bitwidth
        + TryFrom<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage>
        + SwapBytes,
    <<BitOrder::MCUByteArrayType as ConcatBytesNe>::Output as TryFrom<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage>>::Error: core::fmt::Debug,
    BitSeq<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage>: BitSlice<Storage = <<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage>,
    <<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage: From<<<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output>,
    BitSeq<CacheStorage>: BitSlice<Storage = CacheStorage>,
    CacheStorage: Clone+Copy+PartialEq +Bitwidth+ From<<BitOrder::MCUByteArrayType as ConcatBytesNe>::Output>+ TryFrom<u64>
        + ToNeBytes + SwapBytes,
    <CacheStorage as ToNeBytes>::Output: AsSlice<EltType=u8>,
    NativeBitStreamCache<CacheStorage>: BitStreamCache<Storage = CacheStorage>,
{
    #[inline]
    fn drain_impl(&mut self) -> std::io::Result<()>
    where
    {
        let mut cache =
                NativeBitStreamCache::<CacheStorage>::new();

        assert!(self.cache.fill_level() >= cache.size());

        let mcu_chunk_bitwidth =
            <BitOrder::MCUByteArrayType as ConcatBytesNe>::Output::BITWIDTH;

        assert!(cache.size() >= mcu_chunk_bitwidth);
        assert!(cache.size().is_multiple_of(mcu_chunk_bitwidth));
        let num_chunks_needed = cache.size() / mcu_chunk_bitwidth;
        assert!(num_chunks_needed >= 1);

        for _i in 0..num_chunks_needed {
            let chunk =
                <<BitOrder::MCUByteArrayType as ConcatBytesNe>::Output>::try_from(
                    self.cache.peek(mcu_chunk_bitwidth).zext(),
                )
                .unwrap();
            self.cache.skip(mcu_chunk_bitwidth);
            let chunk = chunk
                .get_byte_swapped(BitOrder::CHUNK_ENDIANNESS != get_host_endianness());
            cache.push(
                BitSeq::new(BitLen::new(mcu_chunk_bitwidth), chunk.into())
                    .unwrap(),
            );
        }
        let bytes = cache.peek(cache.size()).zext().to_ne_bytes();
        self.writer.write_all(bytes.as_slice())
    }
}

impl<'a, BitOrder, W, CacheStorage> BitVacuumerDrainImpl<BitOrder,CacheStorage> for BitVacuumerBase<'a, BitOrder, W>
where
    BitOrder: BitOrderTrait + BitStreamTraits + BitVacuumerUseDefaultDrainImpl,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    W: std::io::Write,
    BitOrder::MCUByteArrayType: ConcatBytesNe,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache: core::fmt::Debug + BitStreamCache,
    <BitOrder::MCUByteArrayType as ConcatBytesNe>::Output: Bitwidth
        + TryFrom<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage>
        + SwapBytes,
    <<BitOrder::MCUByteArrayType as ConcatBytesNe>::Output as TryFrom<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage>>::Error: core::fmt::Debug,
    BitVacuumerBase<'a, BitOrder, W>:BitVacuumerDefaultDrainImpl<BitOrder,CacheStorage>,
{
    #[inline]
    fn drain_impl(&mut self) -> std::io::Result<()>
    where
    {
        BitVacuumerDefaultDrainImpl::<BitOrder,CacheStorage>::drain_impl(self)
    }
}

impl<'a, BitOrder, W> BitVacuumerBase<'a, BitOrder, W>
where
    BitOrder: BitOrderTrait + BitStreamTraits,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    Self: BitVacuumerDrainImpl<BitOrder,u32>+BitVacuumerDrainImpl<BitOrder,<<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output>,
    W: std::io::Write,
    BitOrder::MCUByteArrayType: ConcatBytesNe,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache: core::fmt::Debug +Default + BitStreamCache,
    <BitOrder::MCUByteArrayType as ConcatBytesNe>::Output: Bitwidth
        + TryFrom<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage>
        + SwapBytes,
    u32: From<<BitOrder::MCUByteArrayType as ConcatBytesNe>::Output>,
    BitSeq<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache as BitStreamCache>::Storage>: From<BitSeq<u64>>,
{
    #[inline]
    pub fn new(writer: &'a mut W) -> Self {
        Self {
            cache: Default::default(),
            writer,
            _phantom_data: core::marker::PhantomData,
        }
    }

    #[inline]
    fn flush_impl<MCUCacheStorage>(mut self) -> std::io::Result<()>
    where
        MCUCacheStorage: Bitwidth,
        Self: BitVacuumerDrainImpl<BitOrder, u32> + BitVacuumerDrainImpl<BitOrder, MCUCacheStorage>,
    {
        self.drain_priv::<u32>()?;

        if self.cache.fill_level() == 0 {
            return Ok(());
        }

        // Pad with zero bits, so we can drain the partial chunk.
        let desired_fill_level = self
            .cache
            .fill_level()
            .next_multiple_of(MCUCacheStorage::BITWIDTH);
        let padding_bitlen = desired_fill_level
            .checked_sub(self.cache.fill_level())
            .unwrap();

        let bits = BitSeq::new(BitLen::new(padding_bitlen), 0).unwrap();
        self.put(bits)?;

        let num_chunks = <_ as CheckedDivExact>::checked_div_exact(
            self.cache.fill_level(),
            MCUCacheStorage::BITWIDTH,
        )
        .unwrap();

        for _ in 0..num_chunks {
            self.drain_priv::<MCUCacheStorage>()?;
        }

        self.writer.flush()
    }

    #[inline]
    pub fn flush(self) -> std::io::Result<()>
    where
        Self: BitVacuumerDrainImpl<BitOrder, <<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output>,
    {
        self.flush_impl::<<<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output>()
    }

    #[inline]
    pub fn drain_priv<CacheStorage>(&mut self) -> std::io::Result<()>
    where
        CacheStorage: Bitwidth,
        Self: BitVacuumerDrainImpl<BitOrder, CacheStorage>,
    {
        if self.cache.fill_level() < CacheStorage::BITWIDTH {
            return Ok(()); // NOTE: does not mean the cache is empty!
        }

        BitVacuumerDrainImpl::<BitOrder,CacheStorage>::drain_impl(self)?;
        Ok(())
    }

    #[inline]
    pub fn drain(&mut self) -> std::io::Result<()> {
        self.drain_priv::<u32>()
    }

    #[inline]
    pub fn put(&mut self, bits: BitSeq<u64>) -> std::io::Result<()> {
        // NOTE: count may be zero!
        self.drain()?;
        self.cache.push(bits.into());
        Ok(())
    }
}

impl<BitOrder, W> Drop for BitVacuumerBase<'_, BitOrder, W>
where
    BitOrder: BitOrderTrait + BitStreamTraits,
    W: std::io::Write,
    <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
    <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache:
        core::fmt::Debug + BitStreamCache,
{
    #[inline]
    fn drop(&mut self) {
        const ERR: &str = "Unrecoverable Error: trying to drop \
            non-empty BitVacuumer. Did you forget to call `flush()`?";
        assert!(self.cache.fill_level() == 0, "{}", ERR);
    }
}

pub mod jpeg;
pub mod lsb;
pub mod msb;
pub mod msb16;
pub mod msb32;
