//! 1382 MasteringChain: the final steps on the master: the chain from EQ to limiter with what each does, the loudness readings, and a key to compare with the unmastered mix. (compose 39f40aa2)

use ely_nsh_base::{KpiStripVariant, Size, StackVariant, StepsNavVariant, ToggleButtonVariant, kpi_strip, stack, steps_nav, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MasteringChain`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MasteringChainProps {
    /// The chain's stages in order.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// What each stage does.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The stage open.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Integrated loudness, true peak and range, as shown.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// Comparing with the unmastered mix.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// Column or row chain.
    #[prop(default)]
    pub variant: Prop<MasteringChainVariant>,
}

/// The looks of [`MasteringChain`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MasteringChainVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`MasteringChain`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MasteringChainEvent {
    /// A stage was opened.
    #[args(stage)]
    Stage(u32),
    /// Compare was switched.
    #[args(on)]
    Compare(bool),
}

/// the final steps on the master: the chain from EQ to limiter with what each does, the loudness readings, and a key to compare with the unmastered mix.
#[component]
pub fn MasteringChain(props: MasteringChainProps, cx: Scope<MasteringChainEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    steps_nav().label(copy::MG_CHAIN()).steps(props.stages).descriptions(props.notes).current(props.current).step(copy::MG_STEP()).done(copy::MG_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { MasteringChainVariant::Column => StepsNavVariant::Column, MasteringChainVariant::Row => StepsNavVariant::Row }))
                        .on_change(move |i: &u32| cx.emit(MasteringChainEvent::Stage(*i)))
                )
                .child(
                    kpi_strip().label(copy::MG_LOUDNESS()).items(split(copy::MG_TERMS())).values(props.readings).variant(KpiStripVariant::Ink)
                )
                .child(
                    toggle_button().label(copy::MG_COMPARE()).pressed(props.pressed).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(MasteringChainEvent::Compare(*v)))
                )
        })
    })
}
