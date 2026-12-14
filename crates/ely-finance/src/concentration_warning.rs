//! 0443 ConcentrationWarning: a concentration breach: the warning banner, the heaviest positions as tiles and the cap against the largest weight. (compose b5d59089)

use ely_nsh_base::{BannerVariant, StackVariant, TreemapVariant, banner, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConcentrationWarning`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConcentrationWarningProps {
    /// The heaviest positions.
    #[prop(default)]
    pub positions: Prop<Vec<SharedString>>,
    /// Weight per position, percent.
    #[prop(default)]
    pub weights: Prop<Vec<f64>>,
    /// The single-name cap, percent.
    #[prop(default)]
    pub cap: Prop<f64>,
    /// Tiles or outlined tiles.
    #[prop(default)]
    pub variant: Prop<ConcentrationWarningVariant>,
}

/// The looks of [`ConcentrationWarning`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConcentrationWarningVariant {
    /// Filled tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// What a [`ConcentrationWarning`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConcentrationWarningEvent {
    /// A review was asked for.
    Review,
    /// It was dismissed.
    Dismiss,
}

/// a concentration breach: the warning banner, the heaviest positions as tiles and the cap against the largest weight.
#[component]
pub fn ConcentrationWarning(props: ConcentrationWarningProps, cx: Scope<ConcentrationWarningEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let largest = move || props.weights.with(|w| w.iter().copied().fold(0.0f64, f64::max));
            stack().variant(StackVariant::Column)
                .child(
                    banner().message(Prop::bind(move || SharedString::from(copy::CW_MESSAGE().replace("{weight}", &format!("{:.1}", largest())).replace("{cap}", &format!("{:.1}", props.cap.get())))))
                        .action(copy::CW_REVIEW()).dismiss(copy::CW_DISMISS()).variant(BannerVariant::Warning)
                        .on_action(move || cx.emit(ConcentrationWarningEvent::Review))
                        .on_dismiss(move || cx.emit(ConcentrationWarningEvent::Dismiss))
                )
                .child(
                    treemap().label(copy::CW_TITLE()).items(props.positions).values(props.weights).unit(copy::CW_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { ConcentrationWarningVariant::Tiles => TreemapVariant::Tiles, ConcentrationWarningVariant::Outline => TreemapVariant::Outline }))
                )
        })
    })
}
