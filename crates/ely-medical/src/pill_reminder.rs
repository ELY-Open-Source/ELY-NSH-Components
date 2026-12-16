//! 0896 PillReminder: a dose that is due: the medicine, the dose time on segments, a lamp lit while it is due, a key to mark it taken and keys to snooze. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, LedIndicatorVariant, PanelVariant, SegmentDisplayVariant, Size, StackVariant, button, button_group, led_indicator, panel, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PillReminder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PillReminderProps {
    /// The medicine and dose.
    #[prop(default)]
    pub medicine: Prop<SharedString>,
    /// The dose time, `08:00`.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The dose is due now; the lamp is lit.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// LED or LCD time.
    #[prop(default)]
    pub variant: Prop<PillReminderVariant>,
    /// The time's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PillReminder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PillReminderVariant {
    /// An LED time.
    #[default]
    Led,
    /// An LCD time.
    Lcd,
}

/// What a [`PillReminder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PillReminderEvent {
    /// It was taken.
    Taken,
    /// It was put off.
    #[args(minutes)]
    Snooze(u32),
}

/// a dose that is due: the medicine, the dose time on segments, a lamp lit while it is due, a key to mark it taken and keys to snooze.
#[component]
pub fn PillReminder(props: PillReminderProps, cx: Scope<PillReminderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.medicine).variant(PanelVariant::Inset)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::PR_TIME()).value(props.time).places(5).size(props.size)
                                .variant(Prop::bind(move || match props.variant.get() { PillReminderVariant::Led => SegmentDisplayVariant::Led, PillReminderVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            led_indicator().label(copy::PR_DUE()).lit(props.lit).on(copy::PR_NOW()).off(copy::PR_LATER()).variant(LedIndicatorVariant::Accent)
                        )
                )
                .child(
                    button().label(copy::PR_TAKEN()).variant(ButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(PillReminderEvent::Taken))
                )
                .child(
                    button_group().label(copy::PR_SNOOZE()).items(split(copy::PR_SNOOZES())).size(Size::Small).on_press(move |i: &u32| cx.emit(PillReminderEvent::Snooze(if *i == 0 { 10 } else { 30 })))
                )
        })
    })
}
