use super::{Int, xmlparser};

impl_attr_matcher!(
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct DecoderVersion {
        decoder_version: Int,
    }
);
