//! 1379 SleepTimer: stopping playback after a while: the times to pick, a ring for the time left, the minutes left, and a key to cancel. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, ProgressRingVariant, Size, StackVariant, TextVariant, button, progress_ring, segmented_control, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SleepTimer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SleepTimerProps {
    /// The minutes left; 0 when no timer runs.
    #[prop(default)]
    pub left: Prop<f64>,
    /// The minutes the timer was set for.
    #[prop(default)]
    pub total: Prop<f64>,
    /// Tick or segment ring.
    #[prop(default)]
    pub variant: Prop<SleepTimerVariant>,
}

/// The looks of [`SleepTimer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SleepTimerVariant {
    /// A tick ring.
    #[default]
    Ticks,
    /// A segment ring.
    Segments,
}

/// What a [`SleepTimer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SleepTimerEvent {
    /// A time was chosen.
    #[args(minutes)]
    Set(u32),
    /// Cancel was pressed.
    Cancel,
}

/// stopping playback after a while: the times to pick, a ring for the time left, the minutes left, and a key to cancel.
#[component]
pub fn SleepTimer(props: SleepTimerProps, cx: Scope<SleepTimerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let share = move || if props.total.get() > 0.0 { props.left.get() / props.total.get() } else { 0.0 };
            const MINUTES: [u32; 4] = [15, 30, 45, 60];
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::ST_PICK()).items(split(copy::ST_TIMES())).size(Size::Small).on_change(move |i: &u32| cx.emit(SleepTimerEvent::Set(MINUTES.get(*i as usize).copied().unwrap_or(0))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::ST_RING()).value(Prop::bind(share)).format(copy::ST_PERCENT()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { SleepTimerVariant::Ticks => ProgressRingVariant::Ticks, SleepTimerVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            text().variant(TextVariant::Body).text(Prop::bind(move || SharedString::from(copy::ST_LEFT().replace("{n}", &format!("{:.0}", props.left.get())))))
                        )
                )
                .child(
                    button().label(copy::ST_CANCEL()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(SleepTimerEvent::Cancel))
                )
        })
    })
}
