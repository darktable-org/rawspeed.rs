use rawspeed_metadata_camerasxml_parser::camerasxml_parser::blackareas::BlackArea;
use rawspeed_metadata_colorfilterarray::colorfilterarray::{
    ColorVariant,
    dcraw_filter::{DCrawFilter, DCrawFilterError},
};
use rawspeed_std_misc::coord_common::{Coord2D, Dimensions2D};
use rawspeed_std_ndslice::{
    array2dref::Array2DRef, array2drefmut::Array2DRefMut,
    offsetarray2dref::OffsetArray2DRef,
};

#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub enum RawDemuxerError {
    DecoderError(String),
}

impl core::fmt::Display for RawDemuxerError {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RawDemuxerError::DecoderError(error) => {
                write!(f, "RawDemuxerError(DecoderError({error}))")
            }
        }
    }
}

#[non_exhaustive]
#[derive(Debug)]
pub enum DataType {
    U16,
}

pub trait RawDemuxer {
    fn make(&self) -> &str;
    fn model(&self) -> &str;
    fn mode(&self) -> Option<&str>;
    fn canonical_make(&self) -> &str;
    fn canonical_model(&self) -> &str;
    fn canonical_alias(&self) -> &str;
    fn canonical_id(&self) -> String;
    fn iso_speed(&self) -> Option<u32>;
    fn blacklevel(&self) -> Option<u16>;
    fn whitelevel(&self) -> Option<u16>;
    fn blacklevel_separate(&self) -> Option<()>;
    fn wb_coeffs(&self) -> Option<()>;
    fn colormatrix(&self) -> Option<Array2DRef<'_, i16>>;
    fn is_cfa(&self) -> bool;
    fn cfa(
        &self,
        origin: Coord2D,
    ) -> Option<OffsetArray2DRef<'_, ColorVariant>>;
    #[inline]
    fn filters(
        &self,
        origin: Coord2D,
    ) -> Result<DCrawFilter, DCrawFilterError> {
        self.cfa(origin)
            .ok_or(DCrawFilterError::BadDims)?
            .try_into()
    }
    fn bpp(&self) -> usize;
    fn cpp(&self) -> usize;
    fn datatype(&self) -> DataType;
    fn dim_uncropped(&self) -> Dimensions2D<core::num::NonZero<usize>>;
    fn dim_cropped(&self) -> Option<Dimensions2D<core::num::NonZero<usize>>>;
    fn crop_offset(&self) -> Option<Coord2D>;
    fn black_areas(&self) -> Option<&[BlackArea]>;
    fn fuji_rotation_pos(&self) -> Option<u32>;
    fn pixel_aspect_ratio(&self) -> Option<f64>;
    fn bad_pixel_positions(&self) -> Vec<Coord2D>;

    fn decode(
        &self,
        output: &mut Array2DRefMut<'_, u16>,
    ) -> Result<(), RawDemuxerError>;
}
