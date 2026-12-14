//! 0742 SkuDetail: one SKU on a page: its photo and attributes, on hand, allocated and available as readings, and the last thirty days of stock as a trace. (compose ad5a89da)

use ely_nsh_base::{DescriptionListVariant, ImageVariant, KpiStripVariant, PanelVariant, SparklineVariant, StackVariant, description_list, image, kpi_strip, panel, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SkuDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SkuDetailProps {
    /// The product.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The SKU code.
    #[prop(default)]
    pub sku: Prop<SharedString>,
    /// The product photo.
    #[prop(default)]
    pub photo: Prop<SharedString>,
    /// Barcode, size, weight and supplier.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// On hand, allocated and available.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Stock on hand for the last thirty days.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// A line or bar trace.
    #[prop(default)]
    pub variant: Prop<SkuDetailVariant>,
}

/// The looks of [`SkuDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SkuDetailVariant {
    /// A line trace.
    #[default]
    Line,
    /// A bar trace.
    Bars,
}

/// one SKU on a page: its photo and attributes, on hand, allocated and available as readings, and the last thirty days of stock as a trace.
#[component]
pub fn SkuDetail(props: SkuDetailProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.name).meta(props.sku).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            image().src(props.photo).alt(props.name).fallback(copy::SK_NO_PHOTO()).ratio(1.0).variant(ImageVariant::Plate)
                        )
                        .child(
                            description_list().title(copy::SK_ATTRIBUTES()).terms(split(copy::SK_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                        )
                )
                .child(
                    kpi_strip().label(copy::SK_STOCK()).items(split(copy::SK_NAMES())).values(props.values).variant(KpiStripVariant::Ink)
                )
                .child(
                    sparkline().label(copy::SK_TREND()).values(props.trend).unit(copy::SK_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { SkuDetailVariant::Line => SparklineVariant::Line, SkuDetailVariant::Bars => SparklineVariant::Bars }))
                )
        })
    })
}
