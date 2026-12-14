//! 1304 GainStaging: the level at each stage of a channel: a table of stages with their in and out levels, a meter per stage, and a warning on any stage over the ceiling. (compose 39f40aa2)

use ely_nsh_base::{CalloutVariant, PeakMeterVariant, Size, StackVariant, TextVariant, callout, data_table, peak_meter, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GainStaging`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GainStagingProps {
    /// The stages in signal order.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// Each stage's input peak in dBFS.
    #[prop(default)]
    pub inputs: Prop<Vec<f32>>,
    /// Each stage's output peak in dBFS.
    #[prop(default)]
    pub outputs: Prop<Vec<f32>>,
    /// The highest safe peak in dBFS.
    #[prop(default)]
    pub ceiling: Prop<f32>,
    /// Zones or mono meters.
    #[prop(default)]
    pub variant: Prop<GainStagingVariant>,
}

/// The looks of [`GainStaging`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GainStagingVariant {
    /// Zoned meters.
    #[default]
    Zones,
    /// Mono meters.
    Mono,
}

/// What a [`GainStaging`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GainStagingEvent {
    /// A stage was chosen.
    #[args(stage)]
    Select(u32),
}

/// the level at each stage of a channel: a table of stages with their in and out levels, a meter per stage, and a warning on any stage over the ceiling.
#[component]
pub fn GainStaging(props: GainStagingProps, cx: Scope<GainStagingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.stages.with(|s| s.iter().enumerate().map(|(i, n)| vec![n.clone(), SharedString::from(format!("{:.1}", props.inputs.with(|v| v.get(i).copied().unwrap_or(-60.0)))), SharedString::from(format!("{:.1}", props.outputs.with(|v| v.get(i).copied().unwrap_or(-60.0))))]).collect::<Vec<_>>());
            let hot = dynamic(move || { let over = props.outputs.with(|o| o.iter().position(|v| *v > props.ceiling.get())); match over { Some(i) => callout().title(copy::GN_HOT()).body(SharedString::from(copy::GN_HOT_BODY().replace("{stage}", &props.stages.with(|s| s.get(i).cloned().unwrap_or_default())))).variant(CalloutVariant::Warning).into_element(), None => text().variant(TextVariant::Muted).text(SharedString::from(copy::GN_CLEAN())).into_element() } });
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::GN_TABLE()).columns(split(copy::GN_COLUMNS())).rows(Prop::bind(rows)).empty(copy::GN_EMPTY()).size(Size::Small).on_select(move |i: &u32| cx.emit(GainStagingEvent::Select(*i)))
                )
                .child(
                    peak_meter().label(copy::GN_METERS()).channels(props.stages).values(props.outputs).labels(split(copy::GN_METER_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { GainStagingVariant::Zones => PeakMeterVariant::Zones, GainStagingVariant::Mono => PeakMeterVariant::Mono }))
                )
                .child(
                    hot
                )
        })
    })
}
