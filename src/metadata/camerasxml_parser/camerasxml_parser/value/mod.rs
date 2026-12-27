use super::{Str, xmlparser};

impl_attr_matcher!(
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Value<'a> {
        value: Str<'a>,
    }
);
