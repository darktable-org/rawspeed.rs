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
pub struct MCUIndex<T>
where
    T: BitStreamSliceConstraints,
{
    index: usize,
    _phantom: core::marker::PhantomData<T>,
}

impl<T> MCUIndex<T>
where
    T: BitStreamSliceConstraints,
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

impl<T> From<usize> for MCUIndex<T>
where
    T: BitStreamSliceConstraints,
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

impl<T> TryFrom<MCUIndex<T>> for ByteIndex
where
    T: BitStreamSliceConstraints,
{
    type Error = MCUIndexByteOverflow;

    #[inline]
    fn try_from(value: MCUIndex<T>) -> Result<Self, Self::Error> {
        let mcu_size = size_of::<<T as BitStreamTraits>::MCUByteArrayType>();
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
pub struct MCURange<T, R>
where
    T: BitStreamSliceConstraints,
    R: core::ops::RangeBounds<MCUIndex<T>>,
{
    range: R,
    _phantom: core::marker::PhantomData<T>,
}

impl<T, R> MCURange<T, R>
where
    T: BitStreamSliceConstraints,
    R: core::ops::RangeBounds<MCUIndex<T>>,
{
    #[inline]
    const fn new(range: R) -> Self {
        Self {
            range,
            _phantom: core::marker::PhantomData,
        }
    }
}

impl<T, R> From<R> for MCURange<T, R>
where
    T: BitStreamSliceConstraints,
    R: core::ops::RangeBounds<MCUIndex<T>>,
{
    #[inline]
    fn from(value: R) -> Self {
        Self::new(value)
    }
}

pub trait ConvertibleIntoByteRange<T>
where
    T: BitStreamSliceConstraints,
{
    type Output;
}

impl<T> ConvertibleIntoByteRange<T> for core::range::Range<MCUIndex<T>>
where
    T: BitStreamSliceConstraints,
{
    type Output = core::range::Range<usize>;
}

impl<T> TryFrom<MCURange<T, core::range::Range<MCUIndex<T>>>>
    for core::range::Range<usize>
where
    T: BitStreamSliceConstraints,
{
    type Error = MCUIndexByteOverflow;

    #[inline]
    fn try_from(
        range: MCURange<T, core::range::Range<MCUIndex<T>>>,
    ) -> Result<Self, Self::Error> {
        let range = range.range;
        let start = *ByteIndex::try_from(range.start)?;
        let end = *ByteIndex::try_from(range.end)?;
        Ok(core::range::Range { start, end })
    }
}

impl<T> ConvertibleIntoByteRange<T> for core::range::RangeInclusive<MCUIndex<T>>
where
    T: BitStreamSliceConstraints,
{
    type Output = core::range::Range<usize>;
}

impl<T> TryFrom<MCURange<T, core::range::RangeInclusive<MCUIndex<T>>>>
    for core::range::Range<usize>
where
    T: BitStreamSliceConstraints,
    core::range::Range<usize>: TryFrom<
            MCURange<T, core::range::Range<MCUIndex<T>>>,
            Error = MCUIndexByteOverflow,
        >,
{
    type Error = MCUIndexByteOverflow;

    #[inline]
    fn try_from(
        range: MCURange<T, core::range::RangeInclusive<MCUIndex<T>>>,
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

impl<T> ConvertibleIntoByteRange<T> for core::range::RangeFrom<MCUIndex<T>>
where
    T: BitStreamSliceConstraints,
{
    type Output = core::range::RangeFrom<usize>;
}

impl<T> TryFrom<MCURange<T, core::range::RangeFrom<MCUIndex<T>>>>
    for core::range::RangeFrom<usize>
where
    T: BitStreamSliceConstraints,
{
    type Error = MCUIndexByteOverflow;

    #[inline]
    fn try_from(
        range: MCURange<T, core::range::RangeFrom<MCUIndex<T>>>,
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

impl<T> BitStreamSliceConstraints for T where
    T: Clone + Copy + BitOrderTrait + BitStreamTraits
{
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct BitStreamSlice<'a, T>
where
    T: BitStreamSliceConstraints,
{
    input: &'a [u8],
    _phantom: core::marker::PhantomData<T>,
}

impl<'a, T> BitStreamSlice<'a, T>
where
    T: BitStreamSliceConstraints,
{
    const MCU_SIZE: usize =
        size_of::<<T as BitStreamTraits>::MCUByteArrayType>();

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
        R: core::ops::RangeBounds<MCUIndex<T>>
            + ConvertibleIntoByteRange<T, Output = I>
            + Into<MCURange<T, R>>,
        MCURange<T, R>: TryInto<I>,
        I: core::ops::RangeBounds<usize>
            + core::slice::SliceIndex<[u8], Output = [u8]>,
    {
        let index = index.into();
        let index = index.try_into().ok()?;
        let bytes = self.input.get(index)?;
        Some(Self::new(bytes).unwrap())
    }
}

impl<'a, T> TryFrom<&'a [u8]> for BitStreamSlice<'a, T>
where
    T: BitStreamSliceConstraints,
{
    type Error = BitStreamSliceError;

    #[inline]
    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests;
