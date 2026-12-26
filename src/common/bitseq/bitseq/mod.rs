use rawspeed_common_bit_manip::bit_manip::ExtractLowBits;
use rawspeed_common_generic_num::generic_num::common::Bitwidth;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub struct BitLen {
    val: u32,
}

impl BitLen {
    #[inline]
    pub const fn new(val: u32) -> Self {
        Self { val }
    }
}

impl core::ops::Deref for BitLen {
    type Target = u32;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.val
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub struct BitSeq<T> {
    storage: T,
    len: BitLen,
}

impl<T> BitSeq<T> {
    #[inline]
    fn new_unchecked(len: BitLen, value: T) -> Self
    where
        T: Bitwidth,
    {
        assert!(*len <= <T as Bitwidth>::BITWIDTH);
        Self {
            storage: value,
            len,
        }
    }

    #[inline]
    #[expect(clippy::same_name_method)]
    pub fn new(len: BitLen, value: T) -> Option<Self>
    where
        Self: BitSlice<Storage = T>,
    {
        <Self as BitSlice>::new(len, value)
    }
}

#[expect(clippy::len_without_is_empty)]
pub trait BitSlice {
    type Storage;

    fn new(len: BitLen, value: Self::Storage) -> Option<BitSeq<Self::Storage>>;

    fn len(&self) -> BitLen;

    #[must_use]
    fn zext(self) -> Self::Storage;

    #[must_use]
    fn trunc(self, new_len: BitLen) -> Self;

    #[must_use]
    fn trunc_or_self(self, new_len: BitLen) -> Self;
}

pub trait Promote<U> {
    fn promote(self) -> BitSeq<U>;
}

impl<T> BitSlice for BitSeq<T>
where
    T: Clone + Copy + Bitwidth + PartialEq + ExtractLowBits,
{
    type Storage = T;

    #[inline]
    fn new(len: BitLen, value: Self::Storage) -> Option<BitSeq<Self::Storage>> {
        let val = Self::new_unchecked(
            BitLen::new(<Self::Storage as Bitwidth>::BITWIDTH),
            value,
        )
        .trunc_or_self(len);

        if val.zext() != value {
            return None;
        }

        Some(val)
    }

    #[inline]
    fn len(&self) -> BitLen {
        assert!(*self.len <= <Self::Storage as Bitwidth>::BITWIDTH);
        self.len
    }

    #[inline]
    fn zext(self) -> Self::Storage {
        self.storage
    }

    #[inline]
    fn trunc(self, new_len: BitLen) -> Self {
        assert!(*new_len <= <Self::Storage as Bitwidth>::BITWIDTH);
        assert!(*new_len < *self.len());
        let bits = self.zext().extract_low_bits(*new_len);
        Self::new_unchecked(new_len, bits)
    }

    #[inline]
    fn trunc_or_self(self, new_len: BitLen) -> Self {
        assert!(*new_len <= <Self::Storage as Bitwidth>::BITWIDTH);
        assert!(*new_len <= *self.len());
        if *new_len < *self.len() {
            self.trunc(new_len)
        } else {
            self
        }
    }
}

impl<U, T> Promote<U> for BitSeq<T>
where
    Self: BitSlice<Storage = T>,
    U: From<T>,
    BitSeq<U>: BitSlice<Storage = U>,
{
    #[inline]
    fn promote(self) -> BitSeq<U> {
        let len = self.len();
        let value = self.zext();
        BitSeq::new(len, value.into()).unwrap()
    }
}

#[cfg(test)]
mod tests;
