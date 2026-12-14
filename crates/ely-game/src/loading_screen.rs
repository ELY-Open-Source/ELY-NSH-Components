//! 2094 LoadingScreen: a level loading: the area's art, its name and chapter, a bar of how far it has loaded, and a line about what lies ahead. (compose d6285785)

use ely_nsh_base::{HeadingVariant, ImageVariant, ProgressBarVariant, StackVariant, TextVariant, heading, image, progress_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoadingScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoadingScreenProps {
    /// The area's art.
    #[prop(default)]
    pub art: Prop<SharedString>,
    /// The area's name.
    #[prop(default)]
    pub area: Prop<SharedString>,
    /// The chapter.
    #[prop(default)]
    pub chapter: Prop<SharedString>,
    /// How far it has loaded, 0 to 100.
    #[prop(default)]
    pub value: Prop<f64>,
    /// What lies ahead.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// A fill or scanning cells.
    #[prop(default)]
    pub variant: Prop<LoadingScreenVariant>,
}

/// The looks of [`LoadingScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoadingScreenVariant {
    /// A fill.
    #[default]
    Fill,
    /// Scanning cells, the end unknown.
    Scan,
}

/// a level loading: the area's art, its name and chapter, a bar of how far it has loaded, and a line about what lies ahead.
#[component]
pub fn LoadingScreen(props: LoadingScreenProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.art).alt(props.area).fallback(copy::LS_NO_ART()).ratio(2.4).variant(ImageVariant::Bleed)
                )
                .child(
                    heading().text(props.area).index(props.chapter).variant(HeadingVariant::Display)
                )
                .child(
                    text().text(props.note).variant(TextVariant::Muted)
                )
                .child(
                    progress_bar().label(copy::LS_LOADING()).value(props.value).format(copy::LS_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { LoadingScreenVariant::Fill => ProgressBarVariant::Fill, LoadingScreenVariant::Scan => ProgressBarVariant::Scan }))
                )
        })
    })
}
