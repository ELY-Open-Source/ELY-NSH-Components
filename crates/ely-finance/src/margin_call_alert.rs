//! 0440 MarginCallAlert: a margin call: what is owed and by when, counting down; deposit or reduce positions one press away. (compose b5d59089)

use ely_nsh_base::{AlertVariant, CountdownVariant, DescriptionListVariant, StackVariant, alert, countdown, description_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarginCallAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarginCallAlertProps {
    /// Required, deposited and shortfall, as the caller writes them.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// When it is due, in Unix milliseconds.
    #[prop(default)]
    pub deadline: Prop<f64>,
    /// Danger or warning.
    #[prop(default)]
    pub variant: Prop<MarginCallAlertVariant>,
}

/// The looks of [`MarginCallAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarginCallAlertVariant {
    /// A call due now.
    #[default]
    Danger,
    /// A call that is coming.
    Warning,
}

/// What a [`MarginCallAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarginCallAlertEvent {
    /// Deposit was asked for.
    Deposit,
    /// Reducing positions was asked for.
    Reduce,
}

/// a margin call: what is owed and by when, counting down; deposit or reduce positions one press away.
#[component]
pub fn MarginCallAlert(props: MarginCallAlertProps, cx: Scope<MarginCallAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(copy::MC_TITLE()).body(copy::MC_BODY()).action(copy::MC_DEPOSIT()).dismiss(copy::MC_REDUCE())
                        .variant(Prop::bind(move || match props.variant.get() { MarginCallAlertVariant::Danger => AlertVariant::Danger, MarginCallAlertVariant::Warning => AlertVariant::Warning }))
                        .on_action(move || cx.emit(MarginCallAlertEvent::Deposit))
                        .on_dismiss(move || cx.emit(MarginCallAlertEvent::Reduce))
                )
                .child(
                    countdown().label(copy::MC_DUE()).target(props.deadline).units(split(copy::MC_UNITS())).done(copy::MC_OVERDUE()).variant(CountdownVariant::Segments)
                )
                .child(
                    description_list().title(copy::MC_TERMS()).terms(split(copy::MC_TERM_NAMES())).details(props.terms).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
