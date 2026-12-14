//! 2471 SignalTiming: a junction's signal timing: the phase to tune, its green time on a slider, the whole cycle in a stacked bar, and a key to send the plan. (compose 13cd6e1b)

use ely_nsh_base::{BarChartVariant, ButtonVariant, NumberRange, PanelVariant, Size, SliderVariant, bar_chart, button, panel, segmented_control, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SignalTiming`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SignalTimingProps {
    /// The junction.
    #[prop(default)]
    pub junction: Prop<SharedString>,
    /// The phases.
    #[prop(default)]
    pub phases: Prop<Vec<SharedString>>,
    /// Each phase's green time, in seconds.
    #[prop(default)]
    pub greens: Prop<Vec<f64>>,
    /// A bar or a stepped slider.
    #[prop(default)]
    pub variant: Prop<SignalTimingVariant>,
}

/// The looks of [`SignalTiming`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SignalTimingVariant {
    /// A bar.
    #[default]
    Bar,
    /// A stepped slider.
    Steps,
}

/// What a [`SignalTiming`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignalTimingEvent {
    /// The plan was sent.
    #[args(greens)]
    Apply(Vec<f64>),
}

/// a junction's signal timing: the phase to tune, its green time on a slider, the whole cycle in a stacked bar, and a key to send the plan.
#[component]
pub fn SignalTiming(props: SignalTimingProps, cx: Scope<SignalTimingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let phase = signal(0u32);
            let greens = signal(props.greens.get_untracked());
            effect(move || greens.set(props.greens.get()));
            let cycle = move || greens.with(|g| g.iter().sum::<f64>());
            panel().title(props.junction).meta(Prop::bind(move || SharedString::from(copy::ST_CYCLE().replace("{s}", &format!("{:.0}", cycle()))))).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::ST_PHASE()).items(props.phases).value(Prop::bind(move || phase.get())).size(Size::Small).on_change(move |i: &u32| phase.set(*i))
                )
                .child(
                    slider().label(copy::ST_GREEN()).value(Prop::bind(move || vec![greens.with(|g| g.get(phase.get() as usize).copied().unwrap_or(0.0))])).range(NumberRange::new(5.0, 90.0, 1.0)).format(copy::ST_SECONDS())
                        .variant(Prop::bind(move || match props.variant.get() { SignalTimingVariant::Bar => SliderVariant::Bar, SignalTimingVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| if let Some(x) = v.first() { let (i, x) = (phase.get() as usize, *x); greens.update(|g| if let Some(s) = g.get_mut(i) { *s = x }) })
                )
                .child(
                    bar_chart().label(copy::ST_SPLIT()).series(props.phases).values(Prop::bind(move || greens.get().into_iter().map(|g| vec![g]).collect::<Vec<_>>())).categories(split(copy::ST_CATEGORY())).unit(copy::ST_UNIT()).variant(BarChartVariant::Stacked)
                )
                .child(
                    button().label(copy::ST_APPLY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SignalTimingEvent::Apply(greens.get())))
                )
        })
    })
}
