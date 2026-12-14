//! 2044 MerchShelf: the creator's shop: the goods in a carousel with names and prices, the one shown with its sizes, and a key to add it to the bag. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CarouselVariant, SegmentedControlVariant, Size, StackVariant, button, carousel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MerchShelf`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MerchShelfProps {
    /// The goods' pictures.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// The goods.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// The sizes on offer.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// Full slides or a peek.
    #[prop(default)]
    pub variant: Prop<MerchShelfVariant>,
}

/// The looks of [`MerchShelf`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MerchShelfVariant {
    /// A peek of the next.
    #[default]
    Peek,
    /// Full slides.
    Full,
}

/// What a [`MerchShelf`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MerchShelfEvent {
    /// An item was added to the bag.
    #[args(item, size)]
    Add(u32, u32),
}

/// the creator's shop: the goods in a carousel with names and prices, the one shown with its sizes, and a key to add it to the bag.
#[component]
pub fn MerchShelf(props: MerchShelfProps, cx: Scope<MerchShelfEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let size = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    carousel().label(copy::MS_LABEL()).images(props.images).value(Prop::bind(move || at.get())).labels(split(copy::MS_KEYS()))
                        .captions(Prop::bind(move || props.names.with(|n| n.iter().enumerate().map(|(i, s)| SharedString::from(format!("{s} · {}", props.prices.with(|p| p.get(i).cloned().unwrap_or_default())))).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { MerchShelfVariant::Peek => CarouselVariant::Peek, MerchShelfVariant::Full => CarouselVariant::Full }))
                        .on_change(move |i: &u32| at.set(*i))
                )
                .child(
                    segmented_control().label(copy::MS_SIZE()).items(props.sizes).value(Prop::bind(move || size.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                        .on_change(move |i: &u32| size.set(*i))
                )
                .child(
                    button().label(copy::MS_ADD()).variant(ButtonVariant::Primary).on_press(move || cx.emit(MerchShelfEvent::Add(at.get_untracked(), size.get_untracked())))
                )
        })
    })
}
