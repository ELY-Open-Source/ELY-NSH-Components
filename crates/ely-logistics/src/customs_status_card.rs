//! 0711 CustomsStatusCard: a parcel through customs as stops, the declaration's facts, the hold reason when it is held, and the duty to pay with a working key. (compose ad5a89da)

use ely_nsh_base::{CalloutVariant, DescriptionListVariant, LoadingButtonVariant, PanelVariant, StepIndicatorVariant, callout, description_list, loading_button, number_display, panel, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CustomsStatusCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CustomsStatusCardProps {
    /// Submitted, under review, duties assessed or released.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Why it is held; empty when it is not.
    #[prop(default)]
    pub hold: Prop<SharedString>,
    /// HS code, declared value and origin.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The duty owed.
    #[prop(default)]
    pub duty: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// The duty is being paid.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Stops or numbered stops.
    #[prop(default)]
    pub variant: Prop<CustomsStatusCardVariant>,
}

/// The looks of [`CustomsStatusCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CustomsStatusCardVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered stops.
    Numbered,
}

/// What a [`CustomsStatusCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CustomsStatusCardEvent {
    /// Paying the duty was asked for.
    Pay,
}

/// a parcel through customs as stops, the declaration's facts, the hold reason when it is held, and the duty to pay with a working key.
#[component]
pub fn CustomsStatusCard(props: CustomsStatusCardProps, cx: Scope<CustomsStatusCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let held = dynamic(move || if props.hold.get().is_empty() { stack().into_element() } else { callout().title(copy::CS_HELD()).body(props.hold.get()).variant(CalloutVariant::Warning).into_element() });
            panel().title(copy::CS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    step_indicator().items(split(copy::CS_STAGES())).value(props.stage).step_label(copy::CS_STEP()).complete(copy::CS_DONE()).current(copy::CS_NOW()).upcoming(copy::CS_NEXT())
                        .variant(Prop::bind(move || match props.variant.get() { CustomsStatusCardVariant::Stops => StepIndicatorVariant::Stops, CustomsStatusCardVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    held
                )
                .child(
                    description_list().title(copy::CS_DECLARATION()).terms(split(copy::CS_TERMS())).details(props.details).variant(DescriptionListVariant::Cells)
                )
                .child(
                    number_display().label(copy::CS_DUTY()).value(props.duty).decimals(2).unit(props.currency)
                )
                .child(
                    loading_button().label(copy::CS_PAY()).loading(props.loading).variant(LoadingButtonVariant::Primary).on_press(move || cx.emit(CustomsStatusCardEvent::Pay))
                )
        })
    })
}
