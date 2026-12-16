//! 2507 PublicCameraRequest: requesting public camera footage: the camera, the day, the time window, the case number and the reason, and a send key. (compose 5fb7f096)

use ely_nsh_base::{FormVariant, SelectItem, StackVariant, date_picker, form, select, stack, text_area, text_field, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PublicCameraRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PublicCameraRequestProps {
    /// The cameras that can be asked for.
    #[prop(default)]
    pub cameras: Prop<Vec<SharedString>>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<PublicCameraRequestVariant>,
}

/// The looks of [`PublicCameraRequest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PublicCameraRequestVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`PublicCameraRequest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PublicCameraRequestEvent {
    /// The request was sent.
    #[args(camera, day, from, to, case_number, reason)]
    Request(u32, String, String, String, String, String),
}

/// requesting public camera footage: the camera, the day, the time window, the case number and the reason, and a send key.
#[component]
pub fn PublicCameraRequest(props: PublicCameraRequestProps, cx: Scope<PublicCameraRequestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let camera = signal(Option::<SharedString>::None);
            let day = signal(SharedString::default());
            let from = signal(SharedString::from("08:00"));
            let to = signal(SharedString::from("09:00"));
            let case = signal(SharedString::default());
            let reason = signal(SharedString::default());
            let items = move || props.cameras.with(|c| c.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let at = move || camera.with(|c| c.as_ref().and_then(|v| v.parse::<u32>().ok()));
            let missing = move || if at().is_none() { copy::PR_NEED_CAMERA() } else if day.get().is_empty() { copy::PR_NEED_DAY() } else if from.get().as_str() >= to.get().as_str() { copy::PR_BAD_WINDOW() } else if reason.get().trim().is_empty() { copy::PR_NEED_REASON() } else { SharedString::default() };
            form().title(copy::PR_TITLE()).submit(copy::PR_SEND()).invalid(Prop::bind(move || !missing().is_empty())).message(Prop::bind(move || SharedString::from(missing())))
                .variant(Prop::bind(move || match props.variant.get() { PublicCameraRequestVariant::Sheet => FormVariant::Sheet, PublicCameraRequestVariant::Bare => FormVariant::Bare }))
                .on_submit(move || if let (true, Some(c)) = (missing().is_empty(), at()) { cx.emit(PublicCameraRequestEvent::Request(c, day.get().to_string(), from.get().to_string(), to.get().to_string(), case.get().to_string(), reason.get().to_string())) })
                .child(
                    select().label(copy::PR_CAMERA()).items(Prop::bind(items)).value(Prop::bind(move || camera.get())).placeholder(copy::PR_PICK()).on_change(move |v: &String| camera.set(Some(SharedString::from(v.clone()))))
                )
                .child(
                    date_picker().label(copy::PR_DAY()).value(Prop::bind(move || day.get())).keys(split(copy::PR_DAY_KEYS())).weekdays(split(copy::PR_WEEKDAYS())).months(split(copy::PR_MONTHS())).on_change(move |v: &String| day.set(SharedString::from(v.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            time_picker().label(copy::PR_FROM()).value(Prop::bind(move || from.get())).on_change(move |v: &String| from.set(SharedString::from(v.clone())))
                        )
                        .child(
                            time_picker().label(copy::PR_TO()).value(Prop::bind(move || to.get())).on_change(move |v: &String| to.set(SharedString::from(v.clone())))
                        )
                )
                .child(
                    text_field().label(copy::PR_CASE()).value(Prop::bind(move || case.get())).placeholder(copy::PR_CASE_HINT()).on_change(move |v: &String| case.set(SharedString::from(v.clone())))
                )
                .child(
                    text_area().label(copy::PR_REASON()).value(Prop::bind(move || reason.get())).placeholder(copy::PR_REASON_HINT()).max(500).on_change(move |v: &String| reason.set(SharedString::from(v.clone())))
                )
        })
    })
}
