//! 1194 CronScheduleEditor: when a job runs on a timer: presets for common schedules, wheels for minute, hour, day, month and weekday, and the cron line they make. (compose 82517136)

use ely_nsh_base::{MonoReadoutVariant, PickerWheelEvent, PickerWheelVariant, Size, StackVariant, button_group, mono_readout, picker_wheel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CronScheduleEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CronScheduleEditorProps {
    /// The schedule as a cron line, five fields.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Drum or flat wheels.
    #[prop(default)]
    pub variant: Prop<CronScheduleEditorVariant>,
}

/// The looks of [`CronScheduleEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CronScheduleEditorVariant {
    /// Drums.
    #[default]
    Drum,
    /// Flat wheels.
    Flat,
}

/// What a [`CronScheduleEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CronScheduleEditorEvent {
    /// The schedule changed: the cron line.
    #[args(cron)]
    Change(String),
}

/// when a job runs on a timer: presets for common schedules, wheels for minute, hour, day, month and weekday, and the cron line they make.
#[component]
pub fn CronScheduleEditor(props: CronScheduleEditorProps, cx: Scope<CronScheduleEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            fn options() -> Vec<Vec<SharedString>> { let r = |a: u32, b: u32| std::iter::once(SharedString::from("*")).chain((a..=b).map(|n| SharedString::from(n.to_string()))).collect::<Vec<_>>(); vec![r(0, 59), r(0, 23), r(1, 31), r(1, 12), r(0, 6)] }
            fn parse(line: &str) -> Vec<u32> { let o = options(); line.split_whitespace().take(5).enumerate().map(|(c, f)| o[c].iter().position(|x| x.as_ref() == f).unwrap_or(0) as u32).chain(std::iter::repeat(0)).take(5).collect() }
            let picks = signal(parse(&props.value.get_untracked()));
            let line = move || { let o = options(); picks.with(|p| p.iter().enumerate().map(|(c, i)| o[c][*i as usize].to_string()).collect::<Vec<_>>().join(" ")) };
            let presets = ["0 * * * *", "0 0 * * *", "0 0 * * 1"];
            stack().variant(StackVariant::Column)
                .child(
                    button_group().label(copy::CS_PRESET()).items(split(copy::CS_PRESETS())).size(Size::Small)
                        .on_press(move |i: &u32| { picks.set(parse(presets[(*i as usize).min(2)])); cx.emit(CronScheduleEditorEvent::Change(line())) })
                )
                .child(
                    picker_wheel().label(copy::CS_LABEL()).names(split(copy::CS_FIELDS())).columns(options()).values(Prop::bind(move || picks.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CronScheduleEditorVariant::Drum => PickerWheelVariant::Drum, CronScheduleEditorVariant::Flat => PickerWheelVariant::Flat }))
                        .on_change(move |e: &PickerWheelEvent| { let PickerWheelEvent::Change(c, i) = e; picks.update(|p| if let Some(x) = p.get_mut(*c as usize) { *x = *i }); cx.emit(CronScheduleEditorEvent::Change(line())) })
                )
                .child(
                    mono_readout().label(copy::CS_LINE()).unit("").places(14).variant(MonoReadoutVariant::Frame).value(Prop::bind(move || SharedString::from(line())))
                )
        })
    })
}
