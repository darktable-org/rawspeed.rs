use super::*;

#[test]
fn extract_high_bits_zero_out_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for input in <$t>::MIN..<$t>::MAX {
                        const NUM_BITS: u32 = 0;
                        const ALLZEROS: $t = 0;
                        assert_eq!(ALLZEROS, input.extract_high_bits( NUM_BITS));
                    }
                )+
            };
        }

    test!(u8);
    test!(u16);
    // test!(u32);
    // test!(u64);
}

#[test]
fn extract_high_bits_allzero_input_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for num_bits in 0_u32..<$t>::BITWIDTH {
                        const ALLZEROS: $t = 0;
                        assert_eq!(ALLZEROS, ALLZEROS.extract_high_bits( num_bits));
                    }
                )+
            };
        }

    test!(u8);
    test!(u16);
    test!(u32);
    test!(u64);
}

#[test]
fn extract_high_bits_passthrough_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for input in <$t>::MIN..<$t>::MAX {
                        const NUM_BITS: u32 = <$t>::BITWIDTH;
                        assert_eq!(input, input.extract_high_bits( NUM_BITS));
                    }
                )+
            };
        }

    test!(u8);
    test!(u16);
    // test!(u32);
    // test!(u64);
}

#[test]
fn extract_high_bits_allones_input_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for num_bits in 0_u32..<$t>::BITWIDTH {
                        const ALLONES: $t = <$t>::MAX;
                        let res = ALLONES.extract_high_bits( num_bits);
                        assert_eq!((res.trailing_ones() ), num_bits);
                        assert_eq!(
                            (res.leading_zeros() ),
                            ((<$t>::BITWIDTH) - num_bits)
                        );
                    }
                )+
            };
        }

    test!(u8);
    test!(u16);
    test!(u32);
    test!(u64);
}

#[test]
fn extract_high_bits_input_exhaustive_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for input in <$t>::MIN..<$t>::MAX {
                        let mut bits = input;
                        let mut input_reconstructed: $t = 0;
                        for _ in 0..<$t>::BITWIDTH {
                            input_reconstructed <<= 1;
                            input_reconstructed |= bits.extract_high_bits( 1);
                            bits <<= 1;
                        }
                        assert_eq!(input_reconstructed, input);
                    }
                )+
            };
        }

    test!(u8);
    // test!(u16);
    // test!(u32);
    // test!(u64);
}

#[test]
fn extract_high_bits_test() {
    #[derive(Debug, Copy, Clone, PartialEq)]
    #[non_exhaustive]
    #[must_use]
    struct Pat {
        input: u8,
        num_bits: u32,
        output: u8,
    }
    let pats = [
        Pat {
            input: 0b1110_0111_u8,
            num_bits: 1,
            output: 0b0000_0001_u8,
        },
        Pat {
            input: 0b1110_0111_u8,
            num_bits: 2,
            output: 0b0000_0011_u8,
        },
        Pat {
            input: 0b1110_0111_u8,
            num_bits: 6,
            output: 0b0011_1001_u8,
        },
        Pat {
            input: 0b1110_0111_u8,
            num_bits: 7,
            output: 0b0111_0011_u8,
        },
    ];
    for p in pats {
        assert_eq!(p.output, p.input.extract_high_bits(p.num_bits));
    }
}

#[test]
#[should_panic(expected = "num_bits <= <T as Bitwidth>::BITWIDTH")]
fn extract_high_bits_too_many_bits_test() {
    let _ = 0_u8.extract_high_bits(9);
}

//--------------------------------------------------------------------------

#[test]
fn extract_low_bits_zero_out_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for input in <$t>::MIN..<$t>::MAX {
                        const NUM_BITS: u32 = 0;
                        const ALLZEROS: $t = 0;
                        assert_eq!(ALLZEROS, input.extract_low_bits( NUM_BITS));
                    }
                )+
            };
        }

    test!(u8);
    test!(u16);
    // test!(u32);
    // test!(u64);
}

#[test]
fn extract_low_bits_allzero_input_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for num_bits in 0_u32..<$t>::BITWIDTH {
                        const ALLZEROS: $t = 0;
                        assert_eq!(ALLZEROS, ALLZEROS.extract_low_bits( num_bits));
                    }
                )+
            };
        }

    test!(u8);
    test!(u16);
    test!(u32);
    test!(u64);
}

#[test]
fn extract_low_bits_passthrough_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for input in <$t>::MIN..<$t>::MAX {
                        const NUM_BITS: u32 = <$t>::BITWIDTH;
                        assert_eq!(input, input.extract_low_bits( NUM_BITS));
                    }
                )+
            };
        }

    test!(u8);
    test!(u16);
    // test!(u32);
    // test!(u64);
}

#[test]
fn extract_low_bits_allones_input_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for num_bits in 0_u32..<$t>::BITWIDTH {
                        const ALLONES: $t = <$t>::MAX;
                        let res = ALLONES.extract_low_bits( num_bits);
                        assert_eq!((res.trailing_ones() ), num_bits);
                        assert_eq!(
                            (res.leading_zeros() ),
                            ((<$t>::BITWIDTH) - num_bits)
                        );
                    }
                )+
            };
        }

    test!(u8);
    test!(u16);
    test!(u32);
    test!(u64);
}

#[test]
fn extract_low_bits_input_exhaustive_test() {
    macro_rules! test {
            ($($t:ty)+) => {
                $(
                    for input in <$t>::MIN..<$t>::MAX {
                        let mut bits = input;
                        let mut input_reconstructed: $t = 0;
                        for i in 0..<$t>::BITWIDTH {
                            input_reconstructed |= (
                                bits.extract_low_bits( 1) << i
                            );
                            bits >>= 1;
                        }
                        assert_eq!(input_reconstructed, input);
                    }
                )+
            };
        }

    test!(u8);
    // test!(u16);
    // test!(u32);
    // test!(u64);
}

#[test]
fn extract_low_bits_test() {
    #[derive(Debug, Copy, Clone, PartialEq)]
    #[non_exhaustive]
    #[must_use]
    struct Pat {
        input: u8,
        num_bits: u32,
        output: u8,
    }
    let pats = [
        Pat {
            input: 0b1110_0111_u8,
            num_bits: 1,
            output: 0b0000_0001_u8,
        },
        Pat {
            input: 0b1110_0111_u8,
            num_bits: 2,
            output: 0b0000_0011_u8,
        },
        Pat {
            input: 0b1110_0111_u8,
            num_bits: 6,
            output: 0b0010_0111_u8,
        },
        Pat {
            input: 0b1110_0111_u8,
            num_bits: 7,
            output: 0b0110_0111_u8,
        },
    ];
    for p in pats {
        assert_eq!(p.output, p.input.extract_low_bits(p.num_bits));
    }
}

#[test]
#[should_panic(expected = "num_bits <= <T as Bitwidth>::BITWIDTH")]
fn extract_low_bits_too_many_bits_test() {
    let _ = 0_u8.extract_low_bits(9);
}

//--------------------------------------------------------------------------
