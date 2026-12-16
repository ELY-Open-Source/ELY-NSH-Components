//! 2286 UtilityMeters: the monthly utility meter readings: each meter with its last and new reading to type in, the use between them, and the month's total. (compose 247baaca)

use ely_nsh_base::{CaptionVariant, EditableTableEvent, EditableTableVariant, StackVariant, caption, editable_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UtilityMeters`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UtilityMetersProps {
    /// Each meter: meter, last, new, use.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The month's total use.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// Grid or sheet.
    #[prop(default)]
    pub variant: Prop<UtilityMetersVariant>,
}

/// The looks of [`UtilityMeters`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UtilityMetersVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`UtilityMeters`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UtilityMetersEvent {
    /// A reading was typed.
    #[args(row, column, value)]
    Reading(u32, u32, String),
}

/// the monthly utility meter readings: each meter with its last and new reading to type in, the use between them, and the month's total.
#[component]
pub fn UtilityMeters(props: UtilityMetersProps, cx: Scope<UtilityMetersEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    editable_table().label(copy::UM_TITLE()).columns(split(copy::UM_COLUMNS())).rows(props.rows).edit(copy::UM_EDIT()).invalid(copy::UM_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { UtilityMetersVariant::Grid => EditableTableVariant::Grid, UtilityMetersVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; cx.emit(UtilityMetersEvent::Reading(*r, *c, v.clone())) })
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::UM_TOTAL().replace("{total}", &props.total.get())))).variant(CaptionVariant::Figure)
                )
        })
    })
}
