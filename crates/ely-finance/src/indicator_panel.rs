//! 0370 IndicatorPanel: an oscillator under the price, the study picked from a menu and its period set on a knob. (compose b5d59089)

use ely_nsh_base::{PanelVariant, Size, StackVariant, dropdown_menu, knob, line_chart, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IndicatorPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IndicatorPanelProps {
    /// Per study, its line: RSI, MACD, stochastic.
    #[prop(default)]
    pub studies: Prop<Vec<Vec<f64>>>,
    /// Time labels.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The study shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look-back period, 2 to 50 bars.
    #[prop(default)]
    pub period: Prop<f32>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<IndicatorPanelVariant>,
}

/// The looks of [`IndicatorPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IndicatorPanelVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// What a [`IndicatorPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IndicatorPanelEvent {
    /// Another study was picked.
    #[args(index)]
    Study(u32),
    /// The period was turned.
    #[args(bars)]
    Period(f32),
}

/// an oscillator under the price, the study picked from a menu and its period set on a knob.
#[component]
pub fn IndicatorPanel(props: IndicatorPanelProps, cx: Scope<IndicatorPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let study = signal(0u32);
            effect(move || study.set(props.value.get()));
            let names: Vec<SharedString> = [copy::IP_RSI(), copy::IP_MACD(), copy::IP_STOCH()].map(SharedString::from).to_vec();
            panel().title(copy::IP_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { IndicatorPanelVariant::Ruled => PanelVariant::Ruled, IndicatorPanelVariant::Ink => PanelVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::IP_STUDY()).trigger(copy::IP_STUDY()).items(names).value(Prop::bind(move || study.get())).size(Size::Small)
                                .on_change(move |i: &u32| { study.set(*i); cx.emit(IndicatorPanelEvent::Study(*i)); })
                        )
                        .child(
                            knob().label(copy::IP_PERIOD()).value(props.period).min(2.0).max(50.0).step(1.0).size(Size::Small)
                                .on_change(move |v: &f32| cx.emit(IndicatorPanelEvent::Period(*v)))
                        )
                )
                .child(
                    line_chart().label(copy::IP_TITLE()).ticks(props.ticks).unit(copy::IP_UNIT())
                        .series(Prop::bind(move || vec![SharedString::from(&[copy::IP_RSI(), copy::IP_MACD(), copy::IP_STOCH()][study.get() as usize % 3])]))
                        .values(Prop::bind(move || vec![props.studies.with(|s| s.get(study.get() as usize).cloned().unwrap_or_default())]))
                )
        })
    })
}
