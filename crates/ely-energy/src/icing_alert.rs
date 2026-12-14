//! 2332 IcingAlert: ice on the blades: an alert with a key to start de-icing, and each iced turbine with its blade temperature. (compose df1b3680)

use ely_nsh_base::{AlertVariant, ListVariant, Size, StackVariant, alert, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IcingAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IcingAlertProps {
    /// The iced turbines.
    #[prop(default)]
    pub turbines: Prop<Vec<SharedString>>,
    /// Each one's blade temperature.
    #[prop(default)]
    pub temperatures: Prop<Vec<SharedString>>,
    /// A warning or danger.
    #[prop(default)]
    pub variant: Prop<IcingAlertVariant>,
}

/// The looks of [`IcingAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IcingAlertVariant {
    /// A warning.
    #[default]
    Warning,
    /// Danger.
    Danger,
}

/// What a [`IcingAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IcingAlertEvent {
    /// De-icing was started.
    DeIce,
    /// The alert was dismissed.
    Dismiss,
}

/// ice on the blades: an alert with a key to start de-icing, and each iced turbine with its blade temperature.
#[component]
pub fn IcingAlert(props: IcingAlertProps, cx: Scope<IcingAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(copy::IC_TITLE()).body(copy::IC_BODY()).action(copy::IC_DEICE()).dismiss(copy::IC_DISMISS())
                        .variant(Prop::bind(move || match props.variant.get() { IcingAlertVariant::Warning => AlertVariant::Warning, IcingAlertVariant::Danger => AlertVariant::Danger }))
                        .on_action(move || cx.emit(IcingAlertEvent::DeIce)).on_dismiss(move || cx.emit(IcingAlertEvent::Dismiss))
                )
                .child(
                    list().label(copy::IC_LIST()).items(props.turbines).descriptions(props.temperatures).empty(copy::IC_NONE()).variant(ListVariant::Rows).size(Size::Small)
                )
        })
    })
}
