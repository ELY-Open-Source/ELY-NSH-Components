//! 2217 CalibrationRecord: an instrument's calibration: what it is and when it is next due, readings as found and as left at each test point, and whether it passed. (compose 0b56c0d9)

use ely_nsh_base::{DataTableVariant, DescriptionListVariant, HeadingVariant, Size, StackVariant, TagVariant, data_table, description_list, heading, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CalibrationRecord`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CalibrationRecordProps {
    /// The instrument.
    #[prop(default)]
    pub instrument: Prop<SharedString>,
    /// Each detail.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Each detail's value.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Each test point: reference, as found, as left, error.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Whether it passed.
    #[prop(default)]
    pub verified: Prop<bool>,
    /// Outline or ledger.
    #[prop(default)]
    pub variant: Prop<CalibrationRecordVariant>,
}

/// The looks of [`CalibrationRecord`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CalibrationRecordVariant {
    /// An outline table.
    #[default]
    Outline,
    /// A ledger.
    Ledger,
}

/// an instrument's calibration: what it is and when it is next due, readings as found and as left at each test point, and whether it passed.
#[component]
pub fn CalibrationRecord(props: CalibrationRecordProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.instrument).variant(HeadingVariant::Section)
                        )
                        .child(
                            tag().label(Prop::bind(move || SharedString::from(if props.verified.get() { copy::CR_PASS() } else { copy::CR_FAIL() }))).size(Size::Small)
                                .variant(Prop::bind(move || if props.verified.get() { TagVariant::Outline } else { TagVariant::Ink }))
                        )
                )
                .child(
                    description_list().title(copy::CR_DETAILS()).terms(props.terms).details(props.details).variant(DescriptionListVariant::Rows)
                )
                .child(
                    data_table().label(copy::CR_POINTS()).columns(split(copy::CR_COLUMNS())).rows(props.rows).empty(copy::CR_EMPTY()).sort(copy::CR_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CalibrationRecordVariant::Outline => DataTableVariant::Outline, CalibrationRecordVariant::Ledger => DataTableVariant::Ledger }))
                )
        })
    })
}
