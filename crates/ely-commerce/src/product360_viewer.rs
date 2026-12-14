//! 0605 Product360Viewer: a product turned on an endless dial: each detent shows the next frame of the spin, the angle read out beside it. (compose bb3b4726)

use ely_nsh_base::{EndlessEncoderVariant, ImageVariant, Size, StackVariant, endless_encoder, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Product360Viewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct Product360ViewerProps {
    /// The spin's photos, evenly round the turn.
    #[prop(default)]
    pub frames: Prop<Vec<SharedString>>,
    /// The product name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// A ringed or bare dial.
    #[prop(default)]
    pub variant: Prop<Product360ViewerVariant>,
    /// The dial's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`Product360Viewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum Product360ViewerVariant {
    /// A ringed dial.
    #[default]
    Ring,
    /// A bare dial.
    Bare,
}

/// What a [`Product360Viewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum Product360ViewerEvent {
    /// The product was turned to a frame.
    #[args(frame)]
    Turn(u32),
}

/// a product turned on an endless dial: each detent shows the next frame of the spin, the angle read out beside it.
#[component]
pub fn Product360Viewer(props: Product360ViewerProps, cx: Scope<Product360ViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let angles = move || { let n = props.frames.with(|f| f.len()).max(1); (0..n).map(|i| SharedString::from(copy::P3_ANGLE().replace("{deg}", &(i * 360 / n).to_string()))).collect::<Vec<_>>() };
            stack().variant(StackVariant::Column)
                .child(
                    image().alt(props.title).ratio(1.0).fallback(copy::P3_NO_PHOTO()).variant(ImageVariant::Frame)
                        .src(Prop::bind(move || props.frames.with(|f| f.get(at.get() as usize).cloned().unwrap_or_default())))
                )
                .child(
                    endless_encoder().label(copy::P3_TURN()).items(Prop::bind(angles)).value(Prop::bind(move || at.get())).size(props.size)
                        .readout(Prop::bind(move || angles().get(at.get() as usize).cloned().unwrap_or_default()))
                        .variant(Prop::bind(move || match props.variant.get() { Product360ViewerVariant::Ring => EndlessEncoderVariant::Ring, Product360ViewerVariant::Bare => EndlessEncoderVariant::Bare }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(Product360ViewerEvent::Turn(*i)) })
                )
        })
    })
}
