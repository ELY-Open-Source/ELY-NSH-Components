//! 1968 ReadingProgress: how far through a story the reader is: a bar along the top with the share read and the minutes left. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, ProgressBarVariant, Size, StackVariant, caption, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReadingProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReadingProgressProps {
    /// How much is read, 0 to 1.
    #[prop(default)]
    pub read: Prop<f64>,
    /// The minutes the whole story takes.
    #[prop(default)]
    pub minutes: Prop<u32>,
    /// A fill, cells or a scan.
    #[prop(default)]
    pub variant: Prop<ReadingProgressVariant>,
    /// The bar weight.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ReadingProgress`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReadingProgressVariant {
    /// A fill.
    #[default]
    Fill,
    /// Cells.
    Cells,
}

/// how far through a story the reader is: a bar along the top with the share read and the minutes left.
#[component]
pub fn ReadingProgress(props: ReadingProgressProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::RP_LABEL()).format(copy::RP_FORMAT()).size(props.size)
                        .value(Prop::bind(move || props.read.get().clamp(0.0, 1.0) * 100.0))
                        .variant(Prop::bind(move || match props.variant.get() { ReadingProgressVariant::Fill => ProgressBarVariant::Fill, ReadingProgressVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    caption().variant(CaptionVariant::Note)
                        .text(Prop::bind(move || { let left = ((1.0 - props.read.get().clamp(0.0, 1.0)) * props.minutes.get() as f64).ceil() as u32; SharedString::from(copy::RP_LEFT().replace("{n}", &left.to_string())) }))
                )
        })
    })
}
