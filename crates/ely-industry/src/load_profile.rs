//! 2289 LoadProfile: the site load profile: demand for each hour of each weekday as shaded cells, and the busiest hour named. (compose 0b56c0d9)

use ely_nsh_base::{CaptionVariant, HeadingVariant, HeatmapVariant, StackVariant, caption, heading, heatmap, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoadProfile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoadProfileProps {
    /// Each day.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Each hour.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Demand for each day and hour.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The busiest hour.
    #[prop(default)]
    pub peak: Prop<SharedString>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<LoadProfileVariant>,
}

/// The looks of [`LoadProfile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoadProfileVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`LoadProfile`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoadProfileEvent {
    /// A day was picked.
    #[args(day)]
    Day(u32),
}

/// the site load profile: demand for each hour of each weekday as shaded cells, and the busiest hour named.
#[component]
pub fn LoadProfile(props: LoadProfileProps, cx: Scope<LoadProfileEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::LF_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    heatmap().label(copy::LF_TITLE()).rows(props.days).columns(props.hours).values(props.values).legend(split(copy::LF_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { LoadProfileVariant::Cells => HeatmapVariant::Cells, LoadProfileVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(LoadProfileEvent::Day(*i)))
                )
                .child(
                    caption().index(copy::LF_PEAK()).text(props.peak).variant(CaptionVariant::Note)
                )
        })
    })
}
