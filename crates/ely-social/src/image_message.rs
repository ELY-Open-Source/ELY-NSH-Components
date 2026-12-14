//! 1847 ImageMessage: a photo sent in a chat: the picture at its ratio with its caption, the time and delivery under it, and a press that opens it full screen. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, ImageVariant, Size, StackVariant, button, caption, image, lightbox, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ImageMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ImageMessageProps {
    /// The photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The words sent with it.
    #[prop(default)]
    pub caption: Prop<SharedString>,
    /// Its width over its height.
    #[prop(default)]
    pub ratio: Prop<f32>,
    /// When it was sent.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// A framed or bleeding photo.
    #[prop(default)]
    pub variant: Prop<ImageMessageVariant>,
}

/// The looks of [`ImageMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImageMessageVariant {
    /// A framed photo.
    #[default]
    Frame,
    /// A photo to the edges.
    Bleed,
}

/// What a [`ImageMessage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageMessageEvent {
    /// The photo was opened.
    Open,
}

/// a photo sent in a chat: the picture at its ratio with its caption, the time and delivery under it, and a press that opens it full screen.
#[component]
pub fn ImageMessage(props: ImageMessageProps, cx: Scope<ImageMessageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.src).alt(copy::IM_ALT()).caption(props.caption).fallback(copy::IM_MISSING()).ratio(props.ratio)
                        .variant(Prop::bind(move || match props.variant.get() { ImageMessageVariant::Frame => ImageVariant::Frame, ImageMessageVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            caption().text(props.time).variant(CaptionVariant::Note)
                        )
                        .child(
                            button().label(copy::IM_VIEW()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { open.set(true); cx.emit(ImageMessageEvent::Open) })
                        )
                )
                .child(
                    lightbox().open(open).images(Prop::bind(move || vec![props.src.get()])).captions(Prop::bind(move || vec![props.caption.get()])).controls(vec![SharedString::from(copy::IM_CLOSE())]).counter(copy::IM_COUNT()).on_close(move || open.set(false))
                )
        })
    })
}
