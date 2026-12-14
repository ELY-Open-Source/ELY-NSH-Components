//! 2295 ParameterDrift: parameters drifting from their baseline: each parameter's recent trend, how far it has drifted, and the worst flagged. (compose 0b56c0d9)

use ely_nsh_base::{BadgeVariant, ButtonVariant, HeadingVariant, Size, SparklineVariant, StackVariant, badge, button, heading, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParameterDrift`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParameterDriftProps {
    /// Each parameter.
    #[prop(default)]
    pub params: Prop<Vec<SharedString>>,
    /// Each one's recent values.
    #[prop(default)]
    pub trends: Prop<Vec<Vec<f64>>>,
    /// How far each has drifted.
    #[prop(default)]
    pub drift: Prop<Vec<SharedString>>,
    /// The parameter drifted most.
    #[prop(default)]
    pub worst: Prop<u32>,
    /// Line or bars.
    #[prop(default)]
    pub variant: Prop<ParameterDriftVariant>,
}

/// The looks of [`ParameterDrift`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParameterDriftVariant {
    /// Lines.
    #[default]
    Line,
    /// Bars.
    Bars,
}

/// What a [`ParameterDrift`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParameterDriftEvent {
    /// A parameter was opened.
    #[args(param)]
    Open(u32),
}

/// parameters drifting from their baseline: each parameter's recent trend, how far it has drifted, and the worst flagged.
#[component]
pub fn ParameterDrift(props: ParameterDriftProps, cx: Scope<ParameterDriftEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::PA_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Column).children(props.params.get().into_iter().enumerate().map(move |(i, p)| { let k = i as u32;
                        stack().variant(StackVariant::Row)
                        .child(sparkline().label(p.clone()).values(props.trends.with(|t| t.get(i).cloned().unwrap_or_default())).size(Size::Small)
                        .variant(match props.variant.get() { ParameterDriftVariant::Line => SparklineVariant::Line, ParameterDriftVariant::Bars => SparklineVariant::Bars }))
                        .child(badge().label(props.drift.with(|d| d.get(i).cloned().unwrap_or_default())).announce(copy::PA_DRIFT()).size(Size::Small)
                        .variant(if k == props.worst.get() { BadgeVariant::Accent } else { BadgeVariant::Outline }))
                        .child(button().label(copy::PA_OPEN()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(ParameterDriftEvent::Open(k)))).into_element() }).collect::<Vec<_>>()))
                )
        })
    })
}
