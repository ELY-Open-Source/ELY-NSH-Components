//! 2245 InspectionForm: an inspection to record: each characteristic with its nominal and tolerance and a cell for the measured value, how many are in tolerance, and a key to submit. (compose 0b56c0d9)

use ely_nsh_base::{ButtonVariant, EditableTableEvent, EditableTableVariant, HeadingVariant, StackVariant, button, editable_table, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InspectionForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InspectionFormProps {
    /// The part inspected.
    #[prop(default)]
    pub part: Prop<SharedString>,
    /// Each characteristic: name, nominal, tolerance, measured.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A grid or a sheet.
    #[prop(default)]
    pub variant: Prop<InspectionFormVariant>,
}

/// The looks of [`InspectionForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InspectionFormVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`InspectionForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InspectionFormEvent {
    /// A measurement was entered.
    #[args(row, value)]
    Record(u32, String),
    /// The inspection was submitted.
    Submit,
}

/// an inspection to record: each characteristic with its nominal and tolerance and a cell for the measured value, how many are in tolerance, and a key to submit.
#[component]
pub fn InspectionForm(props: InspectionFormProps, cx: Scope<InspectionFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ok = move || props.rows.with(|r| r.iter().filter(|c| { let n = |i: usize| c.get(i).and_then(|v| v.trim().parse::<f64>().ok()); match (n(1), n(2), n(3)) { (Some(a), Some(t), Some(m)) => (m - a).abs() <= t, _ => false } }).count());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.part).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::IF_OK().replace("{n}", &ok().to_string()).replace("{total}", &props.rows.with(|r| r.len()).to_string()))))
                )
                .child(
                    editable_table().label(copy::IF_TITLE()).columns(split(copy::IF_COLUMNS())).rows(props.rows).edit(copy::IF_EDIT()).invalid(copy::IF_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { InspectionFormVariant::Grid => EditableTableVariant::Grid, InspectionFormVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, _, v) = e; cx.emit(InspectionFormEvent::Record(*r, v.clone())) })
                )
                .child(
                    button().label(copy::IF_SUBMIT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(InspectionFormEvent::Submit))
                )
        })
    })
}
