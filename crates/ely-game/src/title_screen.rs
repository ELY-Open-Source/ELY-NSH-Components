//! 2090 TitleScreen: the first screen: the key art, the game's wordmark with its tagline, a press-start key, and the build in the corner. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, ImageVariant, LogoVariant, Size, StackVariant, button, caption, image, logo, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TitleScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TitleScreenProps {
    /// The key art.
    #[prop(default)]
    pub art: Prop<SharedString>,
    /// The game's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its line.
    #[prop(default)]
    pub tagline: Prop<SharedString>,
    /// The build shown in the corner.
    #[prop(default)]
    pub build: Prop<SharedString>,
    /// Art behind or above.
    #[prop(default)]
    pub variant: Prop<TitleScreenVariant>,
}

/// The looks of [`TitleScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TitleScreenVariant {
    /// The art edge to edge.
    #[default]
    Bleed,
    /// The art on a plate.
    Plate,
}

/// What a [`TitleScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TitleScreenEvent {
    /// Start was pressed.
    Start,
}

/// the first screen: the key art, the game's wordmark with its tagline, a press-start key, and the build in the corner.
#[component]
pub fn TitleScreen(props: TitleScreenProps, cx: Scope<TitleScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.art).alt(props.title).fallback(copy::TS_NO_ART()).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { TitleScreenVariant::Bleed => ImageVariant::Bleed, TitleScreenVariant::Plate => ImageVariant::Plate }))
                )
                .child(
                    logo().mark(props.title).tagline(props.tagline).label(props.title).variant(LogoVariant::Lockup).size(Size::Large)
                )
                .child(
                    button().label(copy::TS_START()).variant(ButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(TitleScreenEvent::Start))
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::TS_BUILD().replace("{build}", &props.build.get())))).variant(CaptionVariant::Note)
                )
        })
    })
}
