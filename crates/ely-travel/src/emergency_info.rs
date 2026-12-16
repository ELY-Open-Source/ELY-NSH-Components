//! 1836 EmergencyInfo: help abroad: a large key to call each emergency service with its number, and the embassy's name, address and phone. (compose cd2e5442)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, PanelVariant, Size, StackVariant, button, description_list, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmergencyInfo`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmergencyInfoProps {
    /// The country.
    #[prop(default)]
    pub country: Prop<SharedString>,
    /// Police, ambulance and fire numbers.
    #[prop(default)]
    pub numbers: Prop<Vec<SharedString>>,
    /// The embassy's name, address and phone.
    #[prop(default)]
    pub embassy: Prop<Vec<SharedString>>,
    /// Primary or outline keys.
    #[prop(default)]
    pub variant: Prop<EmergencyInfoVariant>,
}

/// The looks of [`EmergencyInfo`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmergencyInfoVariant {
    /// Primary keys.
    #[default]
    Primary,
    /// Outline keys.
    Outline,
}

/// What a [`EmergencyInfo`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmergencyInfoEvent {
    /// 0 police, 1 ambulance, 2 fire.
    #[args(service)]
    Call(u32),
}

/// help abroad: a large key to call each emergency service with its number, and the embassy's name, address and phone.
#[component]
pub fn EmergencyInfo(props: EmergencyInfoProps, cx: Scope<EmergencyInfoEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keys = dynamic(move || {
              let look = match props.variant.get() { EmergencyInfoVariant::Primary => ButtonVariant::Primary, EmergencyInfoVariant::Outline => ButtonVariant::Outline };
              let numbers = props.numbers.get();
              stack().variant(StackVariant::Grid).columns(3).children(ely_nsh_base::copy::parts(copy::EI_SERVICES()).into_iter().enumerate().map(|(i, s)| button().label(SharedString::from(format!("{s} {}", numbers.get(i).cloned().unwrap_or_default()))).variant(look).size(Size::Large).on_press(move || cx.emit(EmergencyInfoEvent::Call(i as u32))).into_element()).collect::<Vec<_>>())
            });
            panel().title(copy::EI_TITLE()).meta(props.country).variant(PanelVariant::Ink)
                .child(
                    keys
                )
                .child(
                    description_list().title(copy::EI_EMBASSY()).terms(split(copy::EI_TERMS())).details(props.embassy).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
