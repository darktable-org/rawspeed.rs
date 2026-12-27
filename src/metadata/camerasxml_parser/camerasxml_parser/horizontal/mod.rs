use super::{height, xmlparser, y};

impl_elt_matcher!(
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Horizontal {
        y: y::Y,
        height: height::Height,
    }
);

#[cfg(test)]
mod tests;
