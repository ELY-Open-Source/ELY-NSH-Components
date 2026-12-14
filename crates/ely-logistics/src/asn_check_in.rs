//! 0725 AsnCheckIn: checking a delivery against its notice: expected and received per line in an editable sheet, the share received as a bar, the shortfall called out, confirmed with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CalloutVariant, EditableTableEvent, EditableTableVariant, ProgressBarVariant, StackVariant, button, callout, editable_table, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AsnCheckIn`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AsnCheckInProps {
    /// Each line: SKU, product, expected, received.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A grid or a sheet.
    #[prop(default)]
    pub variant: Prop<AsnCheckInVariant>,
}

/// The looks of [`AsnCheckIn`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AsnCheckInVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`AsnCheckIn`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AsnCheckInEvent {
    /// A cell was edited.
    #[args(row, column, value)]
    Change(u32, u32, String),
    /// The delivery was confirmed.
    Confirm,
}

/// checking a delivery against its notice: expected and received per line in an editable sheet, the share received as a bar, the shortfall called out, confirmed with a key.
#[component]
pub fn AsnCheckIn(props: AsnCheckInProps, cx: Scope<AsnCheckInEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lines = signal(Vec::<Vec<SharedString>>::new());
            effect(move || lines.set(props.rows.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let num = |c: Option<&SharedString>| c.and_then(|s| s.parse::<f64>().ok()).unwrap_or_default();
            let sums = move || lines.with(|l| l.iter().fold((0.0, 0.0), |(e, r), row| (e + num(row.get(2)), r + num(row.get(3)))));
            let short = dynamic(move || { let (e, r) = sums(); if r >= e { stack().into_element() } else {
                callout().title(copy::AN_SHORT()).body(SharedString::from(copy::AN_SHORT_BODY().replace("{n}", &format!("{:.0}", e - r)))).variant(CalloutVariant::Warning).into_element() } });
            stack().variant(StackVariant::Column)
                .child(
                    editable_table().label(copy::AN_LABEL()).columns(split(copy::AN_COLUMNS())).rows(Prop::bind(move || lines.get())).edit(copy::AN_EDIT()).invalid(copy::AN_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { AsnCheckInVariant::Grid => EditableTableVariant::Grid, AsnCheckInVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; lines.update(|l| if let Some(cell) = l.get_mut(*r as usize).and_then(|row| row.get_mut(*c as usize)) { *cell = v.clone().into() }); cx.emit(AsnCheckInEvent::Change(*r, *c, v.clone())) })
                )
                .child(
                    progress_bar().label(copy::AN_RECEIVED()).value(Prop::bind(move || { let (e, r) = sums(); if e > 0.0 { r / e * 100.0 } else { 0.0 } })).format(copy::AN_FORMAT()).variant(ProgressBarVariant::Fill)
                )
                .child(
                    short
                )
                .child(
                    button().label(copy::AN_CONFIRM()).variant(ButtonVariant::Primary).on_press(move || cx.emit(AsnCheckInEvent::Confirm))
                )
        })
    })
}
