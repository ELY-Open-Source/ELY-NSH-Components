//! 2387 OutageReport: reporting an outage: what is wrong, the address, what was seen, a box for updates, and a key to send the report. (compose df1b3680)

use ely_nsh_base::{FormVariant, checkbox, form, radio_group, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutageReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutageReportProps {
    /// The address on the account.
    #[prop(default)]
    pub address: Prop<SharedString>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<OutageReportVariant>,
}

/// The looks of [`OutageReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutageReportVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`OutageReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OutageReportEvent {
    /// The report was sent.
    #[args(problem, address, notes, updates)]
    Report(u32, String, String, bool),
}

/// reporting an outage: what is wrong, the address, what was seen, a box for updates, and a key to send the report.
#[component]
pub fn OutageReport(props: OutageReportProps, cx: Scope<OutageReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let problem = signal(0u32);
            let place = signal(props.address.get_untracked());
            effect(move || place.set(props.address.get()));
            let notes = signal(SharedString::default());
            let updates = signal(true);
            let missing = move || if place.get().trim().is_empty() { copy::OR_NEED_ADDRESS() } else { SharedString::default() };
            form().title(copy::OR_TITLE()).submit(copy::OR_SEND())
                .invalid(Prop::bind(move || !missing().is_empty())).message(Prop::bind(move || SharedString::from(missing())))
                .variant(Prop::bind(move || match props.variant.get() { OutageReportVariant::Sheet => FormVariant::Sheet, OutageReportVariant::Bare => FormVariant::Bare }))
                .on_submit(move || if missing().is_empty() { cx.emit(OutageReportEvent::Report(problem.get(), place.get().to_string(), notes.get().to_string(), updates.get())) })
                .child(
                    radio_group().label(copy::OR_PROBLEM()).items(split(copy::OR_PROBLEMS())).value(Prop::bind(move || problem.get())).on_change(move |i: &u32| problem.set(*i))
                )
                .child(
                    text_field().label(copy::OR_ADDRESS()).value(Prop::bind(move || place.get())).placeholder(copy::OR_ADDRESS_HINT()).on_change(move |v: &String| place.set(SharedString::from(v.clone())))
                )
                .child(
                    text_area().label(copy::OR_NOTES()).value(Prop::bind(move || notes.get())).placeholder(copy::OR_NOTES_HINT()).max(500).on_change(move |v: &String| notes.set(SharedString::from(v.clone())))
                )
                .child(
                    checkbox().label(copy::OR_UPDATES()).checked(Prop::bind(move || updates.get())).on_change(move |b: &bool| updates.set(*b))
                )
        })
    })
}
