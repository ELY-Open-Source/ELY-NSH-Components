//! 0823 ImmunizationRecord: the vaccines a person has had on a rail with dates and doses, a code that carries the record for a check-in desk, and a key to share it. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, TimelineVariant, button, qr_code, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ImmunizationRecord`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ImmunizationRecordProps {
    /// The vaccines, oldest first.
    #[prop(default)]
    pub vaccines: Prop<Vec<SharedString>>,
    /// When each was given.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Each one's dose and lot.
    #[prop(default)]
    pub doses: Prop<Vec<SharedString>>,
    /// What the record code carries.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<ImmunizationRecordVariant>,
}

/// The looks of [`ImmunizationRecord`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImmunizationRecordVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`ImmunizationRecord`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImmunizationRecordEvent {
    /// Sharing the record was asked for.
    Share,
}

/// the vaccines a person has had on a rail with dates and doses, a code that carries the record for a check-in desk, and a key to share it.
#[component]
pub fn ImmunizationRecord(props: ImmunizationRecordProps, cx: Scope<ImmunizationRecordEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    timeline().label(copy::IM_LABEL()).events(props.vaccines).times(props.dates).details(props.doses).now(copy::IM_LATEST()).current(Prop::bind(move || props.vaccines.with(|v| v.len().saturating_sub(1) as u32)))
                        .variant(Prop::bind(move || match props.variant.get() { ImmunizationRecordVariant::Rail => TimelineVariant::Rail, ImmunizationRecordVariant::Ledger => TimelineVariant::Ledger }))
                )
                .child(
                    qr_code().value(props.code).label(copy::IM_CODE()).caption(copy::IM_CODE_HINT()).size(Size::Small)
                )
                .child(
                    button().label(copy::IM_SHARE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ImmunizationRecordEvent::Share))
                )
        })
    })
}
