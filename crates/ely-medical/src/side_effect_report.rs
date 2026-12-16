//! 0910 SideEffectReport: reporting a side effect: the medicine, what happened picked as chips, how bad on lit steps, when it began, whether it is still being taken, what happened in words, and a key to send. (compose 7c58d73b)

use ely_nsh_base::{FormVariant, RatingVariant, Size, chip_select, date_picker, form, rating, segmented_nav, switch, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SideEffectReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SideEffectReportProps {
    /// The medicines being taken.
    #[prop(default)]
    pub medicines: Prop<Vec<SharedString>>,
    /// The side effects to pick from.
    #[prop(default)]
    pub effects: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<SideEffectReportVariant>,
}

/// The looks of [`SideEffectReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SideEffectReportVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`SideEffectReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SideEffectReportEvent {
    /// The report was sent.
    #[args(medicine, effects, severity, began, still, note)]
    Send(u32, Vec<String>, u32, String, bool, String),
}

/// reporting a side effect: the medicine, what happened picked as chips, how bad on lit steps, when it began, whether it is still being taken, what happened in words, and a key to send.
#[component]
pub fn SideEffectReport(props: SideEffectReportProps, cx: Scope<SideEffectReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let med = signal(0u32);
            let picked = signal(Vec::<String>::new());
            let level = signal(0u32);
            let began = signal(String::new());
            let still = signal(true);
            let note = signal(String::new());
            form().title(copy::SR_TITLE()).submit(copy::SR_SEND()).invalid(Prop::bind(move || picked.with(|p| p.is_empty()))).message(Prop::bind(move || SharedString::from(if picked.with(|p| p.is_empty()) { copy::SR_PICK() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { SideEffectReportVariant::Sheet => FormVariant::Sheet, SideEffectReportVariant::Bare => FormVariant::Bare }))
                .on_submit(move || { if picked.with(|p| !p.is_empty()) { cx.emit(SideEffectReportEvent::Send(med.get(), picked.get(), level.get(), began.get(), still.get(), note.get())) } })
                .child(
                    segmented_nav().label(copy::SR_MEDICINE()).items(props.medicines).current(Prop::bind(move || med.get())).on_change(move |i: &u32| med.set(*i)).size(Size::Small)
                )
                .child(
                    chip_select().label(copy::SR_WHAT()).items(props.effects).value(Prop::bind(move || picked.with(|p| p.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    rating().label(copy::SR_HOW_BAD()).value(Prop::bind(move || level.get())).total(5).step(copy::SR_STEP()).format(copy::SR_SCALE()).variant(RatingVariant::Bars).on_change(move |n: &u32| level.set(*n))
                )
                .child(
                    date_picker().label(copy::SR_BEGAN()).value(Prop::bind(move || SharedString::from(began.get()))).keys(split(copy::SR_KEYS())).weekdays(split(copy::SR_WEEKDAYS())).months(split(copy::SR_MONTHS())).on_change(move |d: &String| began.set(d.clone()))
                )
                .child(
                    switch().label(copy::SR_STILL()).on(copy::SR_YES()).off(copy::SR_NO()).checked(Prop::bind(move || still.get())).on_change(move |b: &bool| still.set(*b))
                )
                .child(
                    text_area().label(copy::SR_NOTE()).placeholder(copy::SR_NOTE_HINT()).max(600).on_change(move |v: &String| note.set(v.clone()))
                )
        })
    })
}
