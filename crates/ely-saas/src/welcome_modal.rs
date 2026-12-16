//! 1059 WelcomeModal: the first look after signing up: a dialog greeting the person by name over a picture, with a few first moves to pick from. (compose ffc44666)

use ely_nsh_base::{ButtonGroupVariant, DialogVariant, ImageVariant, button_group, dialog, image, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WelcomeModal`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WelcomeModalProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The person's first name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// A framed or bleeding picture.
    #[prop(default)]
    pub variant: Prop<WelcomeModalVariant>,
}

/// The looks of [`WelcomeModal`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WelcomeModalVariant {
    /// A framed picture.
    #[default]
    Frame,
    /// A picture to the edges.
    Bleed,
}

/// What a [`WelcomeModal`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WelcomeModalEvent {
    /// A first move was picked.
    #[args(choice)]
    Pick(u32),
    /// The dialog was closed.
    Close,
}

/// the first look after signing up: a dialog greeting the person by name over a picture, with a few first moves to pick from.
#[component]
pub fn WelcomeModal(props: WelcomeModalProps, cx: Scope<WelcomeModalEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            dialog().open(props.open).title(Prop::bind(move || SharedString::from(copy::WM_TITLE().replace("{name}", &props.name.get())))).variant(DialogVariant::Outline).on_close(move || cx.emit(WelcomeModalEvent::Close))
                .child(
                    image().src(props.src).alt(copy::WM_ALT()).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { WelcomeModalVariant::Frame => ImageVariant::Frame, WelcomeModalVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    text().text(copy::WM_BODY())
                )
                .child(
                    button_group().label(copy::WM_FIRST()).items(split(copy::WM_MOVES())).variant(ButtonGroupVariant::Outline).on_press(move |i: &u32| cx.emit(WelcomeModalEvent::Pick(*i)))
                )
        })
    })
}
