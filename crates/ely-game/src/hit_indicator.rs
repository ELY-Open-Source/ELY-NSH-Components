//! 2080 HitIndicator: where the last hits came from: a ring of eight sectors lit by how hard each side was hit, and the hardest side named. (compose d6285785)

use ely_nsh_base::{CaptionVariant, RadarChartVariant, StackVariant, caption, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HitIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HitIndicatorProps {
    /// The hurt from each side, clockwise from ahead, 0 to 1.
    #[prop(default)]
    pub sides: Prop<Vec<f64>>,
    /// Filled or outlined.
    #[prop(default)]
    pub variant: Prop<HitIndicatorVariant>,
}

/// The looks of [`HitIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HitIndicatorVariant {
    /// Filled.
    #[default]
    Filled,
    /// Outlined.
    Outline,
}

/// where the last hits came from: a ring of eight sectors lit by how hard each side was hit, and the hardest side named.
#[component]
pub fn HitIndicator(props: HitIndicatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let worst = move || props.sides.with(|s| s.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).filter(|(_, v)| **v > 0.0).map(|(i, _)| i));
            stack().variant(StackVariant::Column)
                .child(
                    radar_chart().label(copy::HI_LABEL()).axes(split(copy::HI_SIDES())).series(vec![SharedString::from(copy::HI_SERIES())])
                        .values(Prop::bind(move || vec![props.sides.with(|s| (0..8).map(|i| s.get(i).copied().unwrap_or(0.0)).collect::<Vec<_>>())]))
                        .variant(Prop::bind(move || match props.variant.get() { HitIndicatorVariant::Filled => RadarChartVariant::Filled, HitIndicatorVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    caption().variant(CaptionVariant::Note)
                        .text(Prop::bind(move || SharedString::from(match worst() { Some(i) => copy::HI_FROM().replace("{side}", &ely_nsh_base::copy::part(copy::HI_SIDES(), i)), None => copy::HI_CLEAR().to_string() })))
                )
        })
    })
}
