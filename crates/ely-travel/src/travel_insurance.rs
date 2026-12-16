//! 1837 TravelInsurance: the trip's insurance: the policy and dates on an ink card, what is covered up to what in a table, a key to claim, and where to get help. (compose cd2e5442)

use ely_nsh_base::{CalloutVariant, CardVariant, DataTableVariant, callout, card, data_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TravelInsurance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TravelInsuranceProps {
    /// The insurer and policy.
    #[prop(default)]
    pub policy: Prop<SharedString>,
    /// The dates covered, as shown.
    #[prop(default)]
    pub valid: Prop<SharedString>,
    /// Each cover: what and up to what.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Outline or striped table.
    #[prop(default)]
    pub variant: Prop<TravelInsuranceVariant>,
}

/// The looks of [`TravelInsurance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TravelInsuranceVariant {
    /// An outline table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`TravelInsurance`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TravelInsuranceEvent {
    /// Claim was pressed.
    Claim,
}

/// the trip's insurance: the policy and dates on an ink card, what is covered up to what in a table, a key to claim, and where to get help.
#[component]
pub fn TravelInsurance(props: TravelInsuranceProps, cx: Scope<TravelInsuranceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.policy).body(props.valid).action(copy::IN_CLAIM()).variant(CardVariant::Ink)
                .on_action(move || cx.emit(TravelInsuranceEvent::Claim))
                .child(
                    data_table().label(copy::IN_COVER()).columns(split(copy::IN_COLUMNS())).rows(props.rows).empty(copy::IN_EMPTY()).sort(copy::IN_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { TravelInsuranceVariant::Outline => DataTableVariant::Outline, TravelInsuranceVariant::Striped => DataTableVariant::Striped }))
                )
                .child(
                    callout().title(copy::IN_HELP()).body(copy::IN_HELP_BODY()).variant(CalloutVariant::Note)
                )
        })
    })
}
