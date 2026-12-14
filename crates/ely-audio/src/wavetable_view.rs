//! 1317 WavetableView: a wavetable: the table picker, the frame count, the wave of the frame in use, and a slider to scan through the frames. (compose 39f40aa2)

use ely_nsh_base::{BadgeVariant, NumberRange, Size, SliderVariant, SparklineVariant, StackVariant, badge, dropdown_menu, slider, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WavetableView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WavetableViewProps {
    /// The wavetable names.
    #[prop(default)]
    pub tables: Prop<Vec<SharedString>>,
    /// The table loaded.
    #[prop(default)]
    pub table: Prop<u32>,
    /// Each frame's wave, -1 to 1.
    #[prop(default)]
    pub frames: Prop<Vec<Vec<f64>>>,
    /// The frame in use.
    #[prop(default)]
    pub position: Prop<u32>,
    /// Line or bar wave.
    #[prop(default)]
    pub variant: Prop<WavetableViewVariant>,
}

/// The looks of [`WavetableView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WavetableViewVariant {
    /// A line.
    #[default]
    Line,
    /// Bars.
    Bars,
}

/// What a [`WavetableView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WavetableViewEvent {
    /// Another table was loaded.
    #[args(table)]
    Table(u32),
    /// The scan moved.
    #[args(frame)]
    Position(u32),
}

/// a wavetable: the table picker, the frame count, the wave of the frame in use, and a slider to scan through the frames.
#[component]
pub fn WavetableView(props: WavetableViewProps, cx: Scope<WavetableViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.position.get_untracked());
            effect(move || at.set(props.position.get()));
            let count = move || props.frames.with(|f| f.len().max(1));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::WT_TABLE()).trigger(copy::WT_PICK()).checked(copy::WT_CHECKED()).items(props.tables).value(props.table).size(Size::Small).on_change(move |i: &u32| cx.emit(WavetableViewEvent::Table(*i)))
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(copy::WT_FRAMES().replace("{n}", &count().to_string())))).variant(BadgeVariant::Outline).size(Size::Small)
                        )
                )
                .child(
                    sparkline().label(Prop::bind(move || SharedString::from(copy::WT_FRAME().replace("{n}", &(at.get() + 1).to_string())))).values(Prop::bind(move || props.frames.with(|f| f.get(at.get() as usize).cloned().unwrap_or_default()))).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { WavetableViewVariant::Line => SparklineVariant::Line, WavetableViewVariant::Bars => SparklineVariant::Bars }))
                )
                .child(
                    slider().label(copy::WT_SCAN()).format(copy::WT_SCAN_VALUE()).value(Prop::bind(move || vec![at.get() as f64 + 1.0])).range(Prop::bind(move || NumberRange::new(1.0, count() as f64, 1.0))).variant(SliderVariant::Steps).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| { let f = v.first().copied().unwrap_or(1.0).max(1.0) as u32 - 1; at.set(f); cx.emit(WavetableViewEvent::Position(f)) })
                )
        })
    })
}
