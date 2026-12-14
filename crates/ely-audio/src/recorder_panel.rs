//! 1330 RecorderPanel: a recorder: the take name, record and stop keys, the tape count, the input levels, and a lamp lit while recording. (compose 39f40aa2)

use ely_nsh_base::{LedIndicatorVariant, PeakMeterVariant, Size, StackVariant, TapeCounterVariant, TransportKeyVariant, led_indicator, peak_meter, stack, tape_counter, transport_key};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecorderPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecorderPanelProps {
    /// The take name.
    #[prop(default)]
    pub take: Prop<SharedString>,
    /// The input names.
    #[prop(default)]
    pub inputs: Prop<Vec<SharedString>>,
    /// Each input's level in dBFS, -60 to 0.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// The tape count.
    #[prop(default)]
    pub position: Prop<i32>,
    /// Keys or strip.
    #[prop(default)]
    pub variant: Prop<RecorderPanelVariant>,
}

/// The looks of [`RecorderPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecorderPanelVariant {
    /// Separate keys.
    #[default]
    Keys,
    /// One strip.
    Strip,
}

/// What a [`RecorderPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecorderPanelEvent {
    /// Record was armed or disarmed.
    #[args(on)]
    Record(bool),
    /// Stop was pressed.
    Stop,
}

/// a recorder: the take name, record and stop keys, the tape count, the input levels, and a lamp lit while recording.
#[component]
pub fn RecorderPanel(props: RecorderPanelProps, cx: Scope<RecorderPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rolling = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(props.take).lit(Prop::bind(move || rolling.get())).on(copy::RP_ROLLING()).off(copy::RP_READY()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                        )
                        .child(
                            tape_counter().label(copy::RP_COUNTER()).value(props.position).labels(split(copy::RP_COUNTER_WORDS())).variant(TapeCounterVariant::Ink).size(Size::Small)
                        )
                )
                .child(
                    transport_key().labels(split(copy::RP_KEYS())).playing(Prop::bind(move || rolling.get()))
                        .variant(Prop::bind(move || match props.variant.get() { RecorderPanelVariant::Keys => TransportKeyVariant::Keys, RecorderPanelVariant::Strip => TransportKeyVariant::Strip }))
                        .on_record(move |v: &bool| { rolling.set(*v); cx.emit(RecorderPanelEvent::Record(*v)) })
                        .on_stop(move || { rolling.set(false); cx.emit(RecorderPanelEvent::Stop) })
                )
                .child(
                    peak_meter().label(copy::RP_LEVELS()).channels(props.inputs).values(props.levels).labels(split(copy::RP_LEVEL_WORDS())).variant(PeakMeterVariant::Zones).size(Size::Small)
                )
        })
    })
}
