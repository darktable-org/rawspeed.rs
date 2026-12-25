use rawspeed_common_generic_num::generic_num::common::{Bitwidth, ConstZero};

pub trait ExtractHighBits {
    #[must_use]
    fn extract_high_bits(self, num_bits: u32) -> Self;
}

impl<T> ExtractHighBits for T
where
    T: ConstZero + Bitwidth + core::ops::Shr<u32, Output = T>,
{
    #[inline]
    fn extract_high_bits(self, num_bits: u32) -> Self {
        if num_bits == 0 {
            return <T as ConstZero>::ZERO;
        }
        assert!(num_bits <= <T as Bitwidth>::BITWIDTH);
        let num_low_bits_to_skip = <T as Bitwidth>::BITWIDTH - num_bits;
        assert!(num_low_bits_to_skip < <T as Bitwidth>::BITWIDTH);
        self >> num_low_bits_to_skip
    }
}

pub trait ExtractLowBits {
    #[must_use]
    fn extract_low_bits(self, num_bits: u32) -> Self;
}

impl<T> ExtractLowBits for T
where
    T: ConstZero
        + Bitwidth
        + core::ops::Shl<u32, Output = T>
        + core::ops::Shr<u32, Output = T>,
{
    #[inline]
    fn extract_low_bits(self, num_bits: u32) -> Self {
        if num_bits == 0 {
            return <T as ConstZero>::ZERO;
        }
        assert!(num_bits <= <T as Bitwidth>::BITWIDTH);
        let num_high_padding_bits = <T as Bitwidth>::BITWIDTH - num_bits;
        assert!(num_high_padding_bits < <T as Bitwidth>::BITWIDTH);
        (self << num_high_padding_bits) >> num_high_padding_bits
    }
}

//------------------------------------------------------------------------------

#[cfg(test)]
mod tests;
