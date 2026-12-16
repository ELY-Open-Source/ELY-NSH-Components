//! 2247 NonconformanceReport: a nonconformance to raise: what is wrong, how severe, what to do with the parts, evidence files, and a key to raise it. (compose 247baaca)

use ely_nsh_base::{FileUploadVariant, FormVariant, file_upload, form, radio_group, segmented_control, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NonconformanceReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NonconformanceReportProps {
    /// The part.
    #[prop(default)]
    pub part: Prop<SharedString>,
    /// The report number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<NonconformanceReportVariant>,
}

/// The looks of [`NonconformanceReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NonconformanceReportVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`NonconformanceReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NonconformanceReportEvent {
    /// The report was raised.
    #[args(text, severity, disposition)]
    Raise(String, u32, u32),
}

/// a nonconformance to raise: what is wrong, how severe, what to do with the parts, evidence files, and a key to raise it.
#[component]
pub fn NonconformanceReport(props: NonconformanceReportProps, cx: Scope<NonconformanceReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let text = signal(String::new());
            let severity = signal(0u32);
            let disposition = signal(0u32);
            form().title(Prop::bind(move || SharedString::from(copy::NC_TITLE().replace("{n}", &props.number.get()).replace("{part}", &props.part.get())))).submit(copy::NC_RAISE()).reset(copy::NC_CLEAR())
                .variant(Prop::bind(move || match props.variant.get() { NonconformanceReportVariant::Sheet => FormVariant::Sheet, NonconformanceReportVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(NonconformanceReportEvent::Raise(text.get_untracked(), severity.get_untracked(), disposition.get_untracked())))
                .on_reset(move || { text.set(String::new()); severity.set(0); disposition.set(0) })
                .child(
                    text_area().label(copy::NC_WHAT()).placeholder(copy::NC_WHAT_HINT()).value(Prop::bind(move || SharedString::from(text.get()))).on_change(move |v: &String| text.set(v.clone()))
                )
                .child(
                    segmented_control().label(copy::NC_SEVERITY()).items(split(copy::NC_SEVERITIES())).value(Prop::bind(move || severity.get())).on_change(move |i: &u32| severity.set(*i))
                )
                .child(
                    radio_group().label(copy::NC_DISPOSITION()).items(split(copy::NC_DISPOSITIONS())).value(Prop::bind(move || disposition.get())).on_change(move |i: &u32| disposition.set(*i))
                )
                .child(
                    file_upload().label(copy::NC_EVIDENCE()).labels(ely_nsh_base::copy::parts_n(copy::NC_FILE_WORDS(), 7).into_iter().map(SharedString::from).collect::<Vec<_>>()).limit(10_485_760.0).variant(FileUploadVariant::Compact)
                )
        })
    })
}
