//! 0591 ProductGallery: a product's photos as one large frame that slides between shots, the shots as a strip under it, a press opening the shot full screen. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CarouselVariant, Size, StackVariant, button, carousel, lightbox, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductGallery`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductGalleryProps {
    /// The photos.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each photo's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// Full or peeking slides.
    #[prop(default)]
    pub variant: Prop<ProductGalleryVariant>,
}

/// The looks of [`ProductGallery`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductGalleryVariant {
    /// One photo at a time.
    #[default]
    Full,
    /// The next photo peeks in.
    Peek,
}

/// What a [`ProductGallery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProductGalleryEvent {
    /// Another photo was shown.
    #[args(index)]
    Change(u32),
}

/// a product's photos as one large frame that slides between shots, the shots as a strip under it, a press opening the shot full screen.
#[component]
pub fn ProductGallery(props: ProductGalleryProps, cx: Scope<ProductGalleryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let open = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let strip = dynamic(move || stack().variant(StackVariant::Row).children(props.images.get().into_iter().enumerate().map(|(i, src)| {
                thumbnail().src(src).label(props.captions.with(|v| v.get(i).cloned().unwrap_or_default())).announce(copy::GA_SHOW()).selected(i as u32 == at.get()).size(Size::Small)
                    .on_press(move || { at.set(i as u32); cx.emit(ProductGalleryEvent::Change(i as u32)) })
            })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    carousel().label(copy::GA_LABEL()).images(props.images).captions(props.captions).value(Prop::bind(move || at.get())).labels(split(copy::GA_CONTROLS()))
                        .variant(Prop::bind(move || match props.variant.get() { ProductGalleryVariant::Full => CarouselVariant::Full, ProductGalleryVariant::Peek => CarouselVariant::Peek }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(ProductGalleryEvent::Change(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(strip)
                        .child(
                            button().label(copy::GA_ZOOM()).variant(ButtonVariant::Quiet).on_press(move || open.set(true))
                        )
                )
                .child(
                    lightbox().open(Prop::bind(move || open.get())).images(props.images).captions(props.captions).current(Prop::bind(move || at.get())).controls(split(copy::GA_BOX())).counter(copy::GA_COUNTER())
                        .on_change(move |i: &u32| at.set(*i)).on_close(move || open.set(false))
                )
        })
    })
}
