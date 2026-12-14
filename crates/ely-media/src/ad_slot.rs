//! 2041 AdSlot: a place for an advert: an ad tag set in a drafting frame, the advert's picture and line with its link, and a key to say why it shows or hide it. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CaptionVariant, FrameVariant, IconButtonVariant, IconGlyph, ImageVariant, LinkVariant, Size, StackVariant, button, caption, frame, icon_button, image, link, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AdSlot`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AdSlotProps {
    /// The advert's picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Its line.
    #[prop(default)]
    pub headline: Prop<SharedString>,
    /// Who placed it.
    #[prop(default)]
    pub advertiser: Prop<SharedString>,
    /// The slot's width over height.
    #[prop(default)]
    pub ratio: Prop<f32>,
    /// Brackets or a ruler.
    #[prop(default)]
    pub variant: Prop<AdSlotVariant>,
}

/// The looks of [`AdSlot`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AdSlotVariant {
    /// Brackets.
    #[default]
    Bracket,
    /// A ruler.
    Ruler,
}

/// What a [`AdSlot`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AdSlotEvent {
    /// The advert was opened.
    Open,
    /// Why it shows was asked.
    Why,
    /// The advert was hidden.
    Hide,
}

/// a place for an advert: an ad tag set in a drafting frame, the advert's picture and line with its link, and a key to say why it shows or hide it.
#[component]
pub fn AdSlot(props: AdSlotProps, cx: Scope<AdSlotEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = signal(true);
            let body = dynamic(move || if shown.get() {
              stack().variant(StackVariant::Column)
                .child(image().src(props.src.get()).alt(props.headline.get()).fallback(copy::AD_MISSING()).ratio(props.ratio.get()).variant(ImageVariant::Bleed))
                .child(link().text(props.headline.get()).href("").variant(LinkVariant::External).on_press(move || cx.emit(AdSlotEvent::Open)))
                .child(stack().variant(StackVariant::Row)
                  .child(caption().text(props.advertiser.get()).variant(CaptionVariant::Note))
                  .child(button().label(copy::AD_WHY()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(AdSlotEvent::Why)))
                  .child(icon_button().glyph(IconGlyph::Close).label(copy::AD_HIDE()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || { shown.set(false); cx.emit(AdSlotEvent::Hide) }))).into_element()
            } else { caption().text(copy::AD_HIDDEN()).variant(CaptionVariant::Note).into_element() });
            frame().tag(copy::AD_TAG())
                .variant(Prop::bind(move || match props.variant.get() { AdSlotVariant::Bracket => FrameVariant::Bracket, AdSlotVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    body
                )
        })
    })
}
