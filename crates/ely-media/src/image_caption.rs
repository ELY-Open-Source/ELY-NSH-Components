//! 1961 ImageCaption: a story's picture with its figure number, what it shows and who took it; a press opens it large. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, IconButtonVariant, IconGlyph, ImageVariant, Size, StackVariant, caption, icon_button, image, lightbox, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ImageCaption`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ImageCaptionProps {
    /// The picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// What it shows.
    #[prop(default)]
    pub caption: Prop<SharedString>,
    /// Who took it.
    #[prop(default)]
    pub credit: Prop<SharedString>,
    /// Its figure number.
    #[prop(default)]
    pub figure: Prop<SharedString>,
    /// A framed or bleeding picture.
    #[prop(default)]
    pub variant: Prop<ImageCaptionVariant>,
}

/// The looks of [`ImageCaption`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImageCaptionVariant {
    /// A frame.
    #[default]
    Frame,
    /// Bleeds to the edge.
    Bleed,
}

/// What a [`ImageCaption`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageCaptionEvent {
    /// The picture was opened.
    Open,
}

/// a story's picture with its figure number, what it shows and who took it; a press opens it large.
#[component]
pub fn ImageCaption(props: ImageCaptionProps, cx: Scope<ImageCaptionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let open = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.src).alt(props.caption).fallback(copy::IC_MISSING()).ratio(1.5)
                        .variant(Prop::bind(move || match props.variant.get() { ImageCaptionVariant::Frame => ImageVariant::Frame, ImageCaptionVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            caption().text(props.caption).index(props.figure).variant(CaptionVariant::Figure)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Expand).label(copy::IC_OPEN()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || { open.set(true); cx.emit(ImageCaptionEvent::Open) })
                        )
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::IC_CREDIT().replace("{name}", &props.credit.get())))).variant(CaptionVariant::Note)
                )
                .child(
                    lightbox().open(Prop::bind(move || open.get())).images(Prop::bind(move || vec![props.src.get()])).captions(Prop::bind(move || vec![props.caption.get()])).controls(split(copy::IC_KEYS())).counter(copy::IC_COUNTER())
                        .on_close(move || open.set(false))
                )
        })
    })
}
