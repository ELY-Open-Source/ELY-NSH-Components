//! 0927 AlertThresholdEditor: alert limits for monitored readings: a reading picked, its low and high limits dragged on a range slider, whether to notify the care team, and a key to save. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, NumberRange, PanelVariant, SegmentedControlVariant, SliderVariant, button, panel, segmented_control, slider, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlertThresholdEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlertThresholdEditorProps {
    /// The readings.
    #[prop(default)]
    pub metrics: Prop<Vec<SharedString>>,
    /// Each reading's scale: min, max, step.
    #[prop(default)]
    pub bounds: Prop<Vec<Vec<f64>>>,
    /// Each reading's low limit.
    #[prop(default)]
    pub lows: Prop<Vec<f64>>,
    /// Each reading's high limit.
    #[prop(default)]
    pub highs: Prop<Vec<f64>>,
    /// Each reading's unit.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Outline or solid tabs.
    #[prop(default)]
    pub variant: Prop<AlertThresholdEditorVariant>,
}

/// The looks of [`AlertThresholdEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlertThresholdEditorVariant {
    /// Outline tabs.
    #[default]
    Outline,
    /// Solid tabs.
    Solid,
}

/// What a [`AlertThresholdEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertThresholdEditorEvent {
    /// A limit was saved.
    #[args(metric, low, high, notify)]
    Save(u32, f64, f64, bool),
}

/// alert limits for monitored readings: a reading picked, its low and high limits dragged on a range slider, whether to notify the care team, and a key to save.
#[component]
pub fn AlertThresholdEditor(props: AlertThresholdEditorProps, cx: Scope<AlertThresholdEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let band = signal(vec![0.0f64, 0.0]);
            let notify = signal(true);
            effect(move || { let i = at.get() as usize; band.set(vec![props.lows.with(|l| l.get(i).copied().unwrap_or(0.0)), props.highs.with(|h| h.get(i).copied().unwrap_or(0.0))]) });
            let scale = move || props.bounds.with(|b| b.get(at.get() as usize).cloned().unwrap_or_default());
            let unit = move || props.units.with(|u| u.get(at.get() as usize).cloned().unwrap_or_default());
            panel().title(copy::AT_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::AT_METRIC()).items(props.metrics).value(Prop::bind(move || at.get())).on_change(move |i: &u32| at.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { AlertThresholdEditorVariant::Outline => SegmentedControlVariant::Outline, AlertThresholdEditorVariant::Solid => SegmentedControlVariant::Solid }))
                )
                .child(
                    slider().label(copy::AT_LIMITS()).value(Prop::bind(move || band.get())).thumbs(vec![SharedString::from(copy::AT_LOW()), SharedString::from(copy::AT_HIGH())]).variant(SliderVariant::Range)
                        .range(Prop::bind(move || { let s = scale(); NumberRange::new(s.first().copied().unwrap_or(0.0), s.get(1).copied().unwrap_or(100.0), s.get(2).copied().unwrap_or(1.0)) }))
                        .format(Prop::bind(move || SharedString::from(copy::AT_FORMAT().replace("{unit}", &unit()))))
                        .on_change(move |v: &Vec<f64>| band.set(v.clone()))
                )
                .child(
                    switch().label(copy::AT_NOTIFY()).hint(copy::AT_NOTIFY_HINT()).on(copy::AT_ON()).off(copy::AT_OFF()).checked(Prop::bind(move || notify.get())).on_change(move |b: &bool| notify.set(*b))
                )
                .child(
                    button().label(copy::AT_SAVE()).variant(ButtonVariant::Primary)
                        .on_press(move || { let b = band.get(); cx.emit(AlertThresholdEditorEvent::Save(at.get(), b.first().copied().unwrap_or(0.0), b.get(1).copied().unwrap_or(0.0), notify.get())) })
                )
        })
    })
}
