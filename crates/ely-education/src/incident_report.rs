//! 1025 IncidentReport: reporting something that happened at school: what kind, how serious, when and where, who was involved, what happened, photos, and a key that files the report once the kind and account are given. (compose 06b0671c)

use ely_nsh_base::{DatePickerVariant, FileUploadVariant, FormVariant, SelectItem, Size, TagInputVariant, TextAreaVariant, date_picker, file_upload, form, segmented_control, select, tag_input, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IncidentReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IncidentReportProps {
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<IncidentReportVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`IncidentReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IncidentReportVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`IncidentReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncidentReportEvent {
    /// The report was filed.
    #[args(kind, severity, place, account)]
    File(u32, u32, String, String),
    /// Adding photos was asked for.
    Photos,
}

/// reporting something that happened at school: what kind, how serious, when and where, who was involved, what happened, photos, and a key that files the report once the kind and account are given.
#[component]
pub fn IncidentReport(props: IncidentReportProps, cx: Scope<IncidentReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kind = signal(None::<u32>);
            let severity = signal(0u32);
            let place = signal(String::new());
            let account = signal(String::new());
            let missing = signal(false);
            form().title(copy::IR_TITLE()).submit(copy::IR_FILE()).reset(copy::IR_RESET()).message(Prop::bind(move || SharedString::from(if missing.get() { copy::IR_MISSING() } else { SharedString::default() }))).invalid(Prop::bind(move || missing.get()))
                .variant(Prop::bind(move || match props.variant.get() { IncidentReportVariant::Sheet => FormVariant::Sheet, IncidentReportVariant::Bare => FormVariant::Bare }))
                .on_submit(move || { match kind.get() { Some(k) if account.with(|a| !a.trim().is_empty()) => { missing.set(false); cx.emit(IncidentReportEvent::File(k, severity.get(), place.get(), account.get())) } _ => missing.set(true) } })
                .on_reset(move || { kind.set(None); severity.set(0); place.set(String::new()); account.set(String::new()); missing.set(false) })
                .child(
                    select().label(copy::IR_KIND()).items(split(copy::IR_KINDS()).into_iter().enumerate().map(|(i, k)| SelectItem::new(i.to_string(), k)).collect::<Vec<_>>()).placeholder(copy::IR_PICK()).clear(copy::IR_CLEAR()).size(props.size)
                        .on_change(move |v: &String| kind.set(v.parse().ok()))
                )
                .child(
                    segmented_control().label(copy::IR_SEVERITY()).items(split(copy::IR_SEVERITIES())).value(Prop::bind(move || severity.get())).size(props.size).on_change(move |i: &u32| severity.set(*i))
                )
                .child(
                    date_picker().label(copy::IR_WHEN()).keys(split(copy::IR_DATE_KEYS())).weekdays(split(copy::IR_WEEKDAYS())).months(split(copy::IR_MONTHS())).variant(DatePickerVariant::Time).size(props.size)
                )
                .child(
                    text_field().label(copy::IR_WHERE()).placeholder(copy::IR_WHERE_HINT()).size(props.size).on_change(move |v: &String| place.set(v.clone()))
                )
                .child(
                    tag_input().label(copy::IR_PEOPLE()).add(copy::IR_ADD()).placeholder(copy::IR_PEOPLE_HINT()).remove(copy::IR_REMOVE()).variant(TagInputVariant::Outline).size(props.size)
                )
                .child(
                    text_area().label(copy::IR_ACCOUNT()).placeholder(copy::IR_ACCOUNT_HINT()).max(2000).variant(TextAreaVariant::Grow).on_change(move |v: &String| account.set(v.clone()))
                )
                .child(
                    file_upload().label(copy::IR_PHOTOS()).labels(ely_nsh_base::copy::parts_n(copy::IR_PHOTO_WORDS(), 7).into_iter().map(SharedString::from).collect::<Vec<_>>()).limit(10_000_000.0).variant(FileUploadVariant::Compact).size(props.size).on_choose(move || cx.emit(IncidentReportEvent::Photos))
                )
        })
    })
}
