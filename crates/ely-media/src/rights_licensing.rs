//! 2067 RightsLicensing: the rights on a picture or clip: who owns it, the licence, where and until when it may be used, a warning when it runs out soon, and a key to renew. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DescriptionListVariant, Size, StackVariant, button, callout, description_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RightsLicensing`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RightsLicensingProps {
    /// The asset.
    #[prop(default)]
    pub asset: Prop<SharedString>,
    /// Who owns it.
    #[prop(default)]
    pub owner: Prop<SharedString>,
    /// The licence.
    #[prop(default)]
    pub licence: Prop<SharedString>,
    /// Where it may be used.
    #[prop(default)]
    pub regions: Prop<SharedString>,
    /// When the licence ends.
    #[prop(default)]
    pub expires: Prop<SharedString>,
    /// Days until it ends.
    #[prop(default)]
    pub days: Prop<u32>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<RightsLicensingVariant>,
}

/// The looks of [`RightsLicensing`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RightsLicensingVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`RightsLicensing`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RightsLicensingEvent {
    /// Renewal was asked for.
    Renew,
}

/// the rights on a picture or clip: who owns it, the licence, where and until when it may be used, a warning when it runs out soon, and a key to renew.
#[component]
pub fn RightsLicensing(props: RightsLicensingProps, cx: Scope<RightsLicensingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let warn = dynamic(move || if props.days.get() <= 30 {
              callout().title(copy::RL_SOON()).body(SharedString::from(copy::RL_DAYS().replace("{n}", &props.days.get().to_string()))).variant(CalloutVariant::Warning).into_element()
            } else { stack().variant(StackVariant::Row).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(props.asset).terms(split(copy::RL_TERMS()))
                        .details(Prop::bind(move || vec![props.owner.get(), props.licence.get(), props.regions.get(), props.expires.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { RightsLicensingVariant::Rows => DescriptionListVariant::Rows, RightsLicensingVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    warn
                )
                .child(
                    button().label(copy::RL_RENEW()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(RightsLicensingEvent::Renew))
                )
        })
    })
}
