//! 1581 ScheduleEditor: when an automation runs: the time, and the days of the week as chips. (compose 7fde77d6)

use ely_nsh_base::{ChipSelectVariant, StackVariant, TimePickerVariant, chip_select, stack, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScheduleEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScheduleEditorProps {
    /// The time, as HH:MM.
    #[prop(default)]
    pub at: Prop<SharedString>,
    /// The days chosen.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<ScheduleEditorVariant>,
}

/// The looks of [`ScheduleEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScheduleEditorVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`ScheduleEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScheduleEditorEvent {
    /// The time changed.
    #[args(time)]
    Time(String),
    /// The days changed.
    #[args(days)]
    Days(Vec<String>),
}

/// when an automation runs: the time, and the days of the week as chips.
#[component]
pub fn ScheduleEditor(props: ScheduleEditorProps, cx: Scope<ScheduleEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    time_picker().label(copy::SH_AT()).value(props.at).variant(TimePickerVariant::Period).on_change(move |t: &String| cx.emit(ScheduleEditorEvent::Time(t.clone())))
                )
                .child(
                    chip_select().label(copy::SH_DAYS()).items(split(copy::SH_WEEK())).value(props.days)
                        .variant(Prop::bind(move || match props.variant.get() { ScheduleEditorVariant::Outline => ChipSelectVariant::Outline, ScheduleEditorVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| cx.emit(ScheduleEditorEvent::Days(v.clone())))
                )
        })
    })
}
