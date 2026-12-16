//! 0493 ExportTransactions: exporting transactions: a date range, a file format and whether pending ones count, sent as one request. (compose e926d1c2)

use ely_nsh_base::{DatePickerVariant, FormVariant, Size, date_picker, form, radio_group, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExportTransactions`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExportTransactionsProps {
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<ExportTransactionsVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ExportTransactions`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExportTransactionsVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`ExportTransactions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExportTransactionsEvent {
    /// The export was asked for.
    #[args(range, format, pending)]
    Export(String, u32, bool),
}

/// exporting transactions: a date range, a file format and whether pending ones count, sent as one request.
#[component]
pub fn ExportTransactions(props: ExportTransactionsProps, cx: Scope<ExportTransactionsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let range = signal(String::new());
            let format = signal(0u32);
            let pending = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::EX_TITLE()).submit(copy::EX_SUBMIT())
                .invalid(Prop::bind(move || range.with(String::is_empty))).message(Prop::bind(move || SharedString::from(if range.with(String::is_empty) { copy::EX_PICK() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { ExportTransactionsVariant::Sheet => FormVariant::Sheet, ExportTransactionsVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(ExportTransactionsEvent::Export(range.get(), format.get(), pending.get())))
                .child(
                    date_picker().label(copy::EX_RANGE()).variant(DatePickerVariant::Range).value(Prop::bind(move || SharedString::from(range.get()))).size(props.size)
                        .keys(split(copy::EX_KEYS())).weekdays(split(copy::EX_WEEKDAYS())).months(split(copy::EX_MONTHS()))
                        .on_change(move |v: &String| range.set(v.clone()))
                )
                .child(
                    radio_group().label(copy::EX_FORMAT()).items(split(copy::EX_FORMATS())).hints(split(copy::EX_FORMAT_HINTS())).value(Prop::bind(move || format.get())).size(props.size)
                        .on_change(move |i: &u32| format.set(*i))
                )
                .child(
                    switch().label(copy::EX_PENDING()).on(copy::EX_ON()).off(copy::EX_OFF()).checked(Prop::bind(move || pending.get())).size(props.size)
                        .on_change(move |v: &bool| pending.set(*v))
                )
        })
    })
}
