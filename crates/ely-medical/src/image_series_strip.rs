//! 0881 ImageSeriesStrip: the series in an imaging study as a carousel of key images with each series named, how many series there are, and the one in view picked. (compose 7c58d73b)

use ely_nsh_base::{CarouselVariant, MonoReadoutVariant, Size, StackVariant, carousel, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ImageSeriesStrip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ImageSeriesStripProps {
    /// Each series' key image.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each series' name.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// Full or peeking slides.
    #[prop(default)]
    pub variant: Prop<ImageSeriesStripVariant>,
}

/// The looks of [`ImageSeriesStrip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImageSeriesStripVariant {
    /// Peeking slides.
    #[default]
    Peek,
    /// Full slides.
    Full,
}

/// What a [`ImageSeriesStrip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageSeriesStripEvent {
    /// A series was brought into view.
    #[args(series)]
    Pick(u32),
}

/// the series in an imaging study as a carousel of key images with each series named, how many series there are, and the one in view picked.
#[component]
pub fn ImageSeriesStrip(props: ImageSeriesStripProps, cx: Scope<ImageSeriesStripEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::IS_COUNT()).value(Prop::bind(move || SharedString::from(format!("{}/{}", at.get() + 1, props.images.with(|i| i.len()))))).variant(MonoReadoutVariant::Lcd).size(Size::Small)
                )
                .child(
                    carousel().label(copy::IS_LABEL()).images(props.images).captions(props.series).value(Prop::bind(move || at.get())).labels(split(copy::IS_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { ImageSeriesStripVariant::Peek => CarouselVariant::Peek, ImageSeriesStripVariant::Full => CarouselVariant::Full }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(ImageSeriesStripEvent::Pick(*i)) })
                )
        })
    })
}
