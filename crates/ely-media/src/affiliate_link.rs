//! 2043 AffiliateLink: a product the creator earns from: its picture, name and price, a buy link and a copy key for the link, and the line saying they earn from it. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, CardVariant, CopyButtonVariant, ImageVariant, Size, StackVariant, caption, card, copy_button, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AffiliateLink`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AffiliateLinkProps {
    /// The product's picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The product.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its price.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// Where it is sold.
    #[prop(default)]
    pub store: Prop<SharedString>,
    /// The link.
    #[prop(default)]
    pub url: Prop<SharedString>,
    /// An outline or rail card.
    #[prop(default)]
    pub variant: Prop<AffiliateLinkVariant>,
}

/// The looks of [`AffiliateLink`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AffiliateLinkVariant {
    /// An outline card.
    #[default]
    Outline,
    /// A rail card.
    Rail,
}

/// What a [`AffiliateLink`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AffiliateLinkEvent {
    /// The link was opened.
    Open,
}

/// a product the creator earns from: its picture, name and price, a buy link and a copy key for the link, and the line saying they earn from it.
#[component]
pub fn AffiliateLink(props: AffiliateLinkProps, cx: Scope<AffiliateLinkEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.name).meta(props.price).action(copy::AF_BUY())
                .variant(Prop::bind(move || match props.variant.get() { AffiliateLinkVariant::Outline => CardVariant::Outline, AffiliateLinkVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(AffiliateLinkEvent::Open))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            image().src(props.src).alt(props.name).fallback(copy::AF_MISSING()).ratio(1.0).variant(ImageVariant::Plate)
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    caption().text(props.store).variant(CaptionVariant::Note)
                                )
                                .child(
                                    copy_button().value(props.url).label(copy::AF_COPY()).variant(CopyButtonVariant::Quiet).size(Size::Small)
                                )
                        )
                        .child(
                            caption().text(copy::AF_DISCLOSURE()).variant(CaptionVariant::Note)
                        )
                )
        })
    })
}
