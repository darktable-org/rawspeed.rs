use rawspeed_bitstream_bitstream_encoder::bitvacuumer::{
    AsSlice, BitVacuumerBase, BitVacuumerDrainImpl,
};
use rawspeed_bitstream_bitstreamcache::bitstreamcache::{
    BitStreamCache, BitStreamFlowTrait,
};
use rawspeed_bitstream_bitstreams::{
    bitstreams,
    bitstreams::{BitOrder, BitOrderTrait, BitStreamTraits},
};
use rawspeed_common_bitseq::bitseq::{BitLen, BitSeq};
use rawspeed_common_generic_num::generic_num::{
    bit_transmutation::{ConcatBytesNe, ToNeBytes},
    common::Bitwidth,
};
use rawspeed_memory_endianness::endianness::SwapBytes;
use rawspeed_std_misc::coord_common::RowIndex;
use rawspeed_std_ndslice::array2dref::Array2DRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub struct NumBytes {
    val: usize,
}

impl NumBytes {
    #[inline]
    pub const fn new(val: usize) -> Self {
        Self { val }
    }

    #[inline]
    #[must_use]
    pub const fn val(&self) -> usize {
        self.val
    }
}

impl core::ops::Deref for NumBytes {
    type Target = usize;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.val
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub struct MinimalOutputRowPitch {
    val: NumBytes,
}

impl MinimalOutputRowPitch {
    #[inline]
    pub const fn new(val: NumBytes) -> Self {
        Self { val }
    }

    #[inline]
    pub const fn val(&self) -> NumBytes {
        self.val
    }
}

impl core::ops::Deref for MinimalOutputRowPitch {
    type Target = NumBytes;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.val
    }
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
#[must_use]
pub struct ExtraPadding {
    val: NumBytes,
}

impl ExtraPadding {
    #[inline]
    pub const fn new(val: NumBytes) -> Self {
        Self { val }
    }

    #[inline]
    pub const fn val(&self) -> NumBytes {
        self.val
    }
}

impl core::ops::Deref for ExtraPadding {
    type Target = NumBytes;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.val
    }
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
#[must_use]
pub struct OutputRowPitch {
    base: MinimalOutputRowPitch,
    padding: ExtraPadding,
}

impl OutputRowPitch {
    #[inline]
    pub const fn new_with_padding(
        base: MinimalOutputRowPitch,
        padding: ExtraPadding,
    ) -> Self {
        #![expect(unused_comparisons, clippy::absurd_extreme_comparisons)]
        assert!(padding.val().val() >= 0);
        Self { base, padding }
    }

    #[inline]
    pub const fn val(&self) -> NumBytes {
        NumBytes::new(
            self.base
                .val()
                .val()
                .checked_add(self.padding.val().val())
                .unwrap(),
        )
    }
}

#[derive(Debug)]
struct ByteCountingWriter<'a, W>
where
    W: std::io::Write,
{
    writer: &'a mut W,
    num_bytes: NumBytes,
}

impl<'a, W> ByteCountingWriter<'a, W>
where
    W: std::io::Write,
{
    #[inline]
    #[must_use]
    const fn new(writer: &'a mut W) -> Self {
        Self {
            writer,
            num_bytes: NumBytes::new(0),
        }
    }
}

#[expect(clippy::missing_trait_methods)]
impl<W> std::io::Write for ByteCountingWriter<'_, W>
where
    W: std::io::Write,
{
    #[inline]
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let res = self.writer.write(buf);
        if let Ok(res) = res {
            self.num_bytes =
                NumBytes::new((*self.num_bytes).checked_add(res).unwrap());
        }
        res
    }

    #[inline]
    fn flush(&mut self) -> std::io::Result<()> {
        self.writer.flush()
    }
}

#[derive(Debug)]
#[non_exhaustive]
#[must_use]
pub struct Packer<'a, 'b, W, T>
where
    W: std::io::Write,
{
    writer: &'b mut W,
    bit_order: BitOrder,
    item_bitlen: u32,
    pitch: OutputRowPitch,
    input: Array2DRef<'a, T>,
}

impl<'a, 'b, W, T> Packer<'a, 'b, W, T>
where
    W: std::io::Write,
    T: Copy,
    u64: From<T>,
{
    #[inline]
    pub fn new<F>(
        writer: &'b mut W,
        bit_order: BitOrder,
        item_bitlen: u32,
        input: Array2DRef<'a, T>,
        pitch_adj_cb: F,
    ) -> Self
    where
        F: FnOnce(MinimalOutputRowPitch) -> ExtraPadding,
    {
        #[expect(clippy::unimplemented)]
        if bit_order == BitOrder::JPEG {
            unimplemented!("Bit order {:?} is not packable!", bit_order)
        }
        let min_pitch = MinimalOutputRowPitch::new(NumBytes::new(
            bit_order
                .predict_exact_bitstream_bytelen(
                    input.row_length().get(),
                    item_bitlen,
                )
                .try_into()
                .unwrap(),
        ));
        let extra_padding = pitch_adj_cb(min_pitch);
        let pitch = OutputRowPitch::new_with_padding(min_pitch, extra_padding);
        Self {
            writer,
            bit_order,
            item_bitlen,
            pitch,
            input,
        }
    }

    fn pack_row<BitOrder>(
        &mut self,
        row: RowIndex,
    ) -> std::io::Result<MinimalOutputRowPitch>
    where
        BitOrder: BitOrderTrait + BitStreamTraits,
        <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache: core::fmt::Debug+ Default  + BitStreamCache,
        BitOrder::MCUByteArrayType: ConcatBytesNe,
        <BitOrder::MCUByteArrayType as ConcatBytesNe>::Output: Bitwidth
            + TryFrom<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<
                u64,
            >>::Cache as BitStreamCache>::Storage>
            + SwapBytes,
        <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
        u32: From<<BitOrder::MCUByteArrayType as ConcatBytesNe>::Output>,
        for<'c, 'd> BitVacuumerBase<'d, BitOrder, ByteCountingWriter<'c, W>>:
            BitVacuumerDrainImpl<BitOrder, u32>
            + BitVacuumerDrainImpl<BitOrder,<BitOrder::MCUByteArrayType as ConcatBytesNe>::Output>,
        BitSeq<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<
                u64,
            >>::Cache as BitStreamCache>::Storage>: From<BitSeq<u64>>,
        u64: From<T>,
        <BitOrder as BitStreamTraits>::MCUByteArrayType: ConcatBytesNe,
        <<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output:
             ToNeBytes<Output = <BitOrder as BitStreamTraits>::MCUByteArrayType>
            + TryFrom<u64>
            + ToNeBytes + SwapBytes,
        <<<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output as ToNeBytes>::Output: AsSlice<EltType = u8>,
        <<<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output as TryFrom<u64>>::Error: core::fmt::Debug
{
        let row = self.input.get_row(row).unwrap();
        let mut row_writer = ByteCountingWriter::new(&mut *self.writer);
        let mut vac: BitVacuumerBase<'_, BitOrder, _> =
            BitVacuumerBase::new(&mut row_writer);
        for item in row.iter().copied() {
            let bits = BitSeq::new(BitLen::new(self.item_bitlen), item.into())
                .unwrap();
            vac.put(bits)?;
        }
        vac.flush()?;
        Ok(MinimalOutputRowPitch::new(row_writer.num_bytes))
    }

    fn pack_impl<BitOrder>(&mut self) -> std::io::Result<()>
    where
        BitOrder: BitOrderTrait + BitStreamTraits,
        <<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<u64>>::Cache: core::fmt::Debug +Default + BitStreamCache,
        BitOrder::MCUByteArrayType: ConcatBytesNe,
        <BitOrder::MCUByteArrayType as ConcatBytesNe>::Output: Bitwidth
            + TryFrom<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<
                u64,
            >>::Cache as BitStreamCache>::Storage>
            + SwapBytes,
        <BitOrder as BitStreamTraits>::StreamFlow: BitStreamFlowTrait<u64>,
        u32: From<<BitOrder::MCUByteArrayType as ConcatBytesNe>::Output>,
        for<'c, 'd> BitVacuumerBase<'d, BitOrder, ByteCountingWriter<'c, W>>:
            BitVacuumerDrainImpl<BitOrder,u32>
            + BitVacuumerDrainImpl<BitOrder,<BitOrder::MCUByteArrayType as ConcatBytesNe>::Output>,
        BitSeq<<<<BitOrder as BitStreamTraits>::StreamFlow as BitStreamFlowTrait<
                u64,
            >>::Cache as BitStreamCache>::Storage>: From<BitSeq<u64>>,
        u64: From<T>,
        <BitOrder as BitStreamTraits>::MCUByteArrayType: ConcatBytesNe,
        <<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output:  ToNeBytes<Output = <BitOrder as BitStreamTraits>::MCUByteArrayType>
            + TryFrom<u64>
            + ToNeBytes + SwapBytes,
        <<<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output as ToNeBytes>::Output: AsSlice<EltType = u8>,
        <<<BitOrder as BitStreamTraits>::MCUByteArrayType as ConcatBytesNe>::Output as TryFrom<u64>>::Error: core::fmt::Debug
{
        for row in 0..self.input.num_rows().get() {
            let real_pitch = self.pack_row::<BitOrder>(RowIndex::new(row))?;
            assert_eq!(real_pitch, self.pitch.base);

            let padding = core::iter::repeat_n(0_u8, **self.pitch.padding)
                .collect::<Vec<u8>>();
            self.writer.write_all(&padding)?;
        }
        Ok(())
    }

    #[inline]
    pub fn pack(mut self) -> std::io::Result<OutputRowPitch> {
        match self.bit_order {
            BitOrder::LSB => {
                self.pack_impl::<bitstreams::BitOrderLSB>()?;
            }
            BitOrder::MSB => {
                self.pack_impl::<bitstreams::BitOrderMSB>()?;
            }
            BitOrder::MSB16 => {
                self.pack_impl::<bitstreams::BitOrderMSB16>()?;
            }
            BitOrder::MSB32 => {
                self.pack_impl::<bitstreams::BitOrderMSB32>()?;
            }
            BitOrder::JPEG => unreachable!(),
            _ => unreachable!("TODO"),
        }
        Ok(self.pitch)
    }
}

#[cfg(test)]
mod tests;
