//! 0390 AlgoOrderPanel: a working algorithm: strategy, participation and window set, its fill progress scanning across and start or pause on one key. (compose b5d59089)

use ely_nsh_base::{NumberRange, PanelVariant, ProgressBarVariant, SegmentedControlVariant, Size, StackVariant, ToggleButtonVariant, panel, progress_bar, segmented_control, slider, stack, time_picker, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlgoOrderPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlgoOrderPanelProps {
    /// The parent order's quantity.
    #[prop(default)]
    pub qty: Prop<f64>,
    /// How much has filled.
    #[prop(default)]
    pub filled: Prop<f64>,
    /// The algorithm is working.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Start and end time, `HH:MM`.
    #[prop(default)]
    pub window: Prop<Vec<SharedString>>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<AlgoOrderPanelVariant>,
    /// The controls' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`AlgoOrderPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlgoOrderPanelVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// What a [`AlgoOrderPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlgoOrderPanelEvent {
    /// It was started with this strategy and participation rate.
    #[args(strategy, rate)]
    Start(u32, f64),
    /// It was paused.
    Pause,
}

/// a working algorithm: strategy, participation and window set, its fill progress scanning across and start or pause on one key.
#[component]
pub fn AlgoOrderPanel(props: AlgoOrderPanelProps, cx: Scope<AlgoOrderPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let strategy = signal(0u32);
            let rate = signal(vec![10.0f64]);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let time = move |i: usize| props.window.with(|w| w.get(i).cloned().unwrap_or_default());
            panel().title(copy::AO_TITLE()).meta(Prop::bind(move || SharedString::from(copy::AO_QTY().replace("{qty}", &props.qty.get().to_string()))))
                .variant(Prop::bind(move || match props.variant.get() { AlgoOrderPanelVariant::Ruled => PanelVariant::Ruled, AlgoOrderPanelVariant::Ink => PanelVariant::Ink }))
                .child(
                    segmented_control().label(copy::AO_STRATEGY()).items(split(copy::AO_STRATEGIES())).value(Prop::bind(move || strategy.get())).variant(SegmentedControlVariant::Solid).size(props.size)
                        .disabled(props.running).on_change(move |i: &u32| strategy.set(*i))
                )
                .child(
                    slider().label(copy::AO_RATE()).format(copy::AO_RATE_FORMAT()).value(Prop::bind(move || rate.get())).range(NumberRange::new(1.0, 50.0, 1.0)).size(props.size)
                        .disabled(props.running).on_change(move |v: &Vec<f64>| rate.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            time_picker().label(copy::AO_START()).value(Prop::bind(move || time(0))).size(props.size).disabled(props.running)
                        )
                        .child(
                            time_picker().label(copy::AO_END()).value(Prop::bind(move || time(1))).size(props.size).disabled(props.running)
                        )
                )
                .child(
                    progress_bar().label(copy::AO_PROGRESS()).format(copy::AO_PROGRESS_FORMAT()).variant(ProgressBarVariant::Scan).size(props.size)
                        .value(Prop::bind(move || if props.qty.get() > 0.0 { props.filled.get() / props.qty.get() } else { 0.0 }))
                )
                .child(
                    toggle_button().label(Prop::bind(move || SharedString::from(if props.running.get() { copy::AO_PAUSE() } else { copy::AO_START_ALGO() }))).pressed(props.running).variant(ToggleButtonVariant::Accent).size(props.size)
                        .on_change(move |on: &bool| if *on { cx.emit(AlgoOrderPanelEvent::Start(strategy.get(), rate.with(|r| r[0]))) } else { cx.emit(AlgoOrderPanelEvent::Pause) })
                )
        })
    })
}
