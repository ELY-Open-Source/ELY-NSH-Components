//! 0442 GreeksPanel: the book's option greeks on a parameter readout, the one picked drawn against the underlying's price. (compose b5d59089)

use ely_nsh_base::{LineChartVariant, PanelVariant, ParameterReadoutVariant, line_chart, panel, parameter_readout};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GreeksPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GreeksPanelProps {
    /// Delta, gamma, theta, vega and rho.
    #[prop(default)]
    pub greeks: Prop<Vec<f32>>,
    /// Per greek, its value across the price grid.
    #[prop(default)]
    pub curves: Prop<Vec<Vec<f64>>>,
    /// Underlying prices along the grid.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The greek drawn.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Ink or paper readout.
    #[prop(default)]
    pub variant: Prop<GreeksPanelVariant>,
}

/// The looks of [`GreeksPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GreeksPanelVariant {
    /// An inverted readout.
    #[default]
    Ink,
    /// A paper readout.
    Paper,
}

/// What a [`GreeksPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GreeksPanelEvent {
    /// Another greek was picked.
    #[args(index)]
    Select(u32),
}

/// the book's option greeks on a parameter readout, the one picked drawn against the underlying's price.
#[component]
pub fn GreeksPanel(props: GreeksPanelProps, cx: Scope<GreeksPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            effect(move || pick.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::GK_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    parameter_readout().label(copy::GK_TITLE()).names(split(copy::GK_NAMES())).values(props.greeks).stored(props.greeks).value(Prop::bind(move || pick.get())).labels(split(copy::GK_LABELS()))
                        .variant(Prop::bind(move || match props.variant.get() { GreeksPanelVariant::Ink => ParameterReadoutVariant::Ink, GreeksPanelVariant::Paper => ParameterReadoutVariant::Paper }))
                        .on_select(move |i: &u32| { pick.set(*i); cx.emit(GreeksPanelEvent::Select(*i)); })
                )
                .child(
                    line_chart().label(copy::GK_CURVE()).ticks(props.ticks).unit(copy::GK_UNIT()).variant(LineChartVariant::Line)
                        .series(Prop::bind(move || vec![SharedString::from(ely_nsh_base::copy::parts(copy::GK_NAMES()).into_iter().nth(pick.get() as usize).unwrap_or_default().to_owned())]))
                        .values(Prop::bind(move || vec![props.curves.with(|c| c.get(pick.get() as usize).cloned().unwrap_or_default())]))
                )
        })
    })
}
