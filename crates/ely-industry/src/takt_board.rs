//! 2228 TaktBoard: the takt board over the line: seconds left in this takt on big segments, the takt used as a bar, and plan against actual so far. (compose 247baaca)

use ely_nsh_base::{KpiStripVariant, SegmentDisplayVariant, Size, StackVariant, kpi_strip, led_bar, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaktBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaktBoardProps {
    /// The takt time, in seconds.
    #[prop(default)]
    pub takt: Prop<u32>,
    /// Seconds into this takt.
    #[prop(default)]
    pub elapsed: Prop<u32>,
    /// Units planned so far.
    #[prop(default)]
    pub plan: Prop<u32>,
    /// Units made so far.
    #[prop(default)]
    pub actual: Prop<u32>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<TaktBoardVariant>,
}

/// The looks of [`TaktBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaktBoardVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// the takt board over the line: seconds left in this takt on big segments, the takt used as a bar, and plan against actual so far.
#[component]
pub fn TaktBoard(props: TaktBoardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segment_display().label(copy::TB_LEFT()).value(Prop::bind(move || SharedString::from(props.takt.get().saturating_sub(props.elapsed.get()).to_string()))).unit(copy::TB_SECONDS()).places(4u32).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { TaktBoardVariant::Led => SegmentDisplayVariant::Led, TaktBoardVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    led_bar().label(copy::TB_USED()).value(Prop::bind(move || { let t = props.takt.get(); if t == 0 { 0.0 } else { (props.elapsed.get() as f32 / t as f32).min(1.0) } })).readout(copy::TB_READOUT()).segments(30u32)
                )
                .child(
                    kpi_strip().label(copy::TB_SCORE()).items(split(copy::TB_TERMS()))
                        .values(Prop::bind(move || vec![SharedString::from(props.plan.get().to_string()), SharedString::from(props.actual.get().to_string()), SharedString::from(format!("{:+}", props.actual.get() as i64 - props.plan.get() as i64))]))
                        .variant(KpiStripVariant::Ink)
                )
        })
    })
}
