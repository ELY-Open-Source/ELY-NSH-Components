//! 2229 OperatorLogin: signing on at a station: the station, operator number and PIN, the reason when it fails, and a badge scan instead. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, LoginFormEvent, LoginFormVariant, StackVariant, button, login_form, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OperatorLogin`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OperatorLoginProps {
    /// The station.
    #[prop(default)]
    pub station: Prop<SharedString>,
    /// Why the sign-on failed.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Whether it is checking.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A card or bare.
    #[prop(default)]
    pub variant: Prop<OperatorLoginVariant>,
}

/// The looks of [`OperatorLogin`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OperatorLoginVariant {
    /// A card.
    #[default]
    Card,
    /// Bare.
    Bare,
}

/// What a [`OperatorLogin`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OperatorLoginEvent {
    /// The operator signed on.
    #[args(operator, pin)]
    Submit(String, String),
    /// A badge scan was asked for.
    Scan,
}

/// signing on at a station: the station, operator number and PIN, the reason when it fails, and a badge scan instead.
#[component]
pub fn OperatorLogin(props: OperatorLoginProps, cx: Scope<OperatorLoginEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    login_form().title(Prop::bind(move || SharedString::from(copy::OL_TITLE().replace("{station}", &props.station.get())))).labels(split(copy::OL_WORDS())).submit(copy::OL_SUBMIT()).error(props.error).loading(props.loading)
                        .variant(Prop::bind(move || match props.variant.get() { OperatorLoginVariant::Card => LoginFormVariant::Card, OperatorLoginVariant::Bare => LoginFormVariant::Bare }))
                        .on_submit(move |e: &LoginFormEvent| if let LoginFormEvent::Submit(u, p, _) = e { cx.emit(OperatorLoginEvent::Submit(u.clone(), p.clone())) })
                )
                .child(
                    button().label(copy::OL_SCAN()).variant(ButtonVariant::Outline).on_press(move || cx.emit(OperatorLoginEvent::Scan))
                )
        })
    })
}
