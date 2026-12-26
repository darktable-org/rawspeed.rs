use rawspeed_bitstream_bitstreams::bitstreams::{
    BitOrderTrait, BitStreamTraits,
};
use rawspeed_common_exact_ops::exact_ops::div::CheckedDivExact;

#[derive(Debug, Clone, Copy)]
struct ByteIndex {
    index: usize,
}

impl ByteIndex {
    #[must_use]
    #[inline]
    const fn new(index: usize) -> Self {
        Self { index }
    }
}

impl core::ops::Deref for ByteIndex {
    type Target = usize;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.index
    }
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
#[must_use]
pub struct MCUIndex<BitOrder>
where
    BitOrder: BitStreamSliceConstraints,
{
    index: usize,
    _phantom: core::marker::PhantomData<BitOrder>,
}

impl<BitOrder> MCUIndex<BitOrder>
where
    BitOrder: BitStreamSliceConstraints,
{
    #[inline]
    pub const fn new(index: usize) -> Self {
        Self {
            index,
            _phantom: core::marker::PhantomData,
        }
    }

    #[must_use]
    #[inline]
    pub const fn val(&self) -> usize {
        self.index
    }
}

impl<BitOrder> From<usize> for MCUIndex<BitOrder>
where
    BitOrder: BitStreamSliceConstraints,
{
    #[inline]
    fn from(index: usize) -> Self {
        Self::new(index)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct MCUIndexByteOverflow;

impl<BitOrder> TryFrom<MCUIndex<BitOrder>> for ByteIndex
where
    BitOrder: BitStreamSliceConstraints,
{
    type Error = MCUIndexByteOverflow;

    #[inline]
    fn try_from(value: MCUIndex<BitOrder>) -> Result<Self, Self::Error> {
        let mcu_size =
            size_of::<<BitOrder as BitStreamTraits>::MCUByteArrayType>();
        value
            .val()
            .checked_mul(mcu_size)
            .ok_or(MCUIndexByteOverflow)
            .map(Self::new)
    }
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
#[must_use]
pub struct MCURange<BitOrder, R>
where
    BitOrder: BitStreamSliceConstraints,
    R: core::ops::RangeBounds<MCUIndex<BitOrder>>,
{
    range: R,
    _phantom: core::marker::PhantomData<BitOrder>,
}

impl<BitOrder, R> MCURange<BitOrder, R>
where
    BitOrder: BitStreamSliceConstraints,
    R: core::ops::RangeBounds<MCUIndex<BitOrder>>,
{
    #[inline]
    const fn new(range: R) -> Self {
        Self {
            range,
            _phantom: core::marker::PhantomData,
        }
    }
}

impl<BitOrder, R> From<R> for MCURange<BitOrder, R>
where
    BitOrder: BitStreamSliceConstraints,
    R: core::ops::RangeBounds<MCUIndex<BitOrder>>,
{
    #[inline]
    fn from(value: R) -> Self {
        Self::new(value)
    }
}

pub trait ConvertibleIntoByteRange<BitOrder>
where
    BitOrder: BitStreamSliceConstraints,
{
    type Output;
}

impl<BitOrder> ConvertibleIntoByteRange<BitOrder>
    for core::range::Range<MCUIndex<BitOrder>>
where
    BitOrder: BitStreamSliceConstraints,
{
    type Output = core::range::Range<usize>;
}

impl<BitOrder>
    TryFrom<MCURange<BitOrder, core::range::Range<MCUIndex<BitOrder>>>>
    for core::range::Range<usize>
where
    BitOrder: BitStreamSliceConstraints,
{
    type Error = MCUIndexByteOverflow;

    #[inline]
    fn try_from(
        range: MCURange<BitOrder, core::range::Range<MCUIndex<BitOrder>>>,
    ) -> Result<Self, Self::Error> {
        let range = range.range;
        let start = *ByteIndex::try_from(range.start)?;
        let end = *ByteIndex::try_from(range.end)?;
        Ok(core::range::Range { start, end })
    }
}

impl<BitOrder> ConvertibleIntoByteRange<BitOrder>
    for core::range::RangeInclusive<MCUIndex<BitOrder>>
where
    BitOrder: BitStreamSliceConstraints,
{
    type Output = core::range::Range<usize>;
}

impl<BitOrder>
    TryFrom<MCURange<BitOrder, core::range::RangeInclusive<MCUIndex<BitOrder>>>>
    for core::range::Range<usize>
where
    BitOrder: BitStreamSliceConstraints,
    core::range::Range<usize>: TryFrom<
            MCURange<BitOrder, core::range::Range<MCUIndex<BitOrder>>>,
            Error = MCUIndexByteOverflow,
        >,
{
    type Error = MCUIndexByteOverflow;

    #[inline]
    fn try_from(
        range: MCURange<
            BitOrder,
            core::range::RangeInclusive<MCUIndex<BitOrder>>,
        >,
    ) -> Result<Self, Self::Error> {
        let range = range.range;
        let start = range.start;
        let end = range
            .last
            .val()
            .checked_add(1)
            .ok_or(MCUIndexByteOverflow)?;
        MCURange::from(core::range::Range {
            start,
            end: end.into(),
        })
        .try_into()
    }
}

impl<BitOrder> ConvertibleIntoByteRange<BitOrder>
    for core::range::RangeFrom<MCUIndex<BitOrder>>
where
    BitOrder: BitStreamSliceConstraints,
{
    type Output = core::range::RangeFrom<usize>;
}

impl<BitOrder>
    TryFrom<MCURange<BitOrder, core::range::RangeFrom<MCUIndex<BitOrder>>>>
    for core::range::RangeFrom<usize>
where
    BitOrder: BitStreamSliceConstraints,
{
    type Error = MCUIndexByteOverflow;

    #[inline]
    fn try_from(
        range: MCURange<BitOrder, core::range::RangeFrom<MCUIndex<BitOrder>>>,
    ) -> Result<Self, Self::Error> {
        let range = range.range;
        let start = *ByteIndex::try_from(range.start)?;
        Ok(core::range::RangeFrom { start })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum BitStreamSliceError {
    InputIsEmpty,
    InputIsTruncated,
}

pub trait BitStreamSliceConstraints:
    Clone + Copy + BitOrderTrait + BitStreamTraits
{
}

impl<BitOrder> BitStreamSliceConstraints for BitOrder where
    BitOrder: Clone + Copy + BitOrderTrait + BitStreamTraits
{
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct BitStreamSlice<'a, BitOrder>
where
    BitOrder: BitStreamSliceConstraints,
{
    input: &'a [u8],
    _phantom: core::marker::PhantomData<BitOrder>,
}

impl<'a, BitOrder> BitStreamSlice<'a, BitOrder>
where
    BitOrder: BitStreamSliceConstraints,
{
    const MCU_SIZE: usize =
        size_of::<<BitOrder as BitStreamTraits>::MCUByteArrayType>();

    #[inline]
    pub const fn new(input: &'a [u8]) -> Result<Self, BitStreamSliceError> {
        if input.is_empty() {
            return Err(BitStreamSliceError::InputIsEmpty);
        }
        if !input.len().is_multiple_of(Self::MCU_SIZE) {
            return Err(BitStreamSliceError::InputIsTruncated);
        }
        Ok(Self {
            input,
            _phantom: core::marker::PhantomData,
        })
    }

    #[must_use]
    #[inline]
    pub fn mcu_count(&self) -> usize {
        CheckedDivExact::checked_div_exact(self.input.len(), Self::MCU_SIZE)
            .unwrap()
    }

    #[must_use]
    #[inline]
    pub const fn get_bytes(&self) -> &'a [u8] {
        self.input
    }

    #[must_use]
    #[inline]
    pub fn get<R, I>(&self, index: R) -> Option<Self>
    where
        R: core::ops::RangeBounds<MCUIndex<BitOrder>>
            + ConvertibleIntoByteRange<BitOrder, Output = I>
            + Into<MCURange<BitOrder, R>>,
        MCURange<BitOrder, R>: TryInto<I>,
        I: core::ops::RangeBounds<usize>
            + core::slice::SliceIndex<[u8], Output = [u8]>,
    {
        let index = index.into();
        let index = index.try_into().ok()?;
        let bytes = self.input.get(index)?;
        Some(Self::new(bytes).unwrap())
    }
}

impl<'a, BitOrder> TryFrom<&'a [u8]> for BitStreamSlice<'a, BitOrder>
where
    BitOrder: BitStreamSliceConstraints,
{
    type Error = BitStreamSliceError;

    #[inline]
    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests;
