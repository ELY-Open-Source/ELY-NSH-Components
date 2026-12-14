//! 1401 SafeAreaOverlay: the title safe and action safe frames over the picture, with a choice of which to show. (compose dd463052)

use ely_nsh_base::{AspectRatioVariant, FrameVariant, ImageVariant, Size, StackVariant, aspect_ratio, frame, image, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SafeAreaOverlay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SafeAreaOverlayProps {
    /// The picture under the frames.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Width over height.
    #[prop(default)]
    pub ratio: Prop<f32>,
    /// Bracket or ruler frames.
    #[prop(default)]
    pub variant: Prop<SafeAreaOverlayVariant>,
}

/// The looks of [`SafeAreaOverlay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SafeAreaOverlayVariant {
    /// Bracket frames.
    #[default]
    Bracket,
    /// Ruler frames.
    Ruler,
}

/// What a [`SafeAreaOverlay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SafeAreaOverlayEvent {
    /// The frames shown: 0 both, 1 action, 2 title, 3 none.
    #[args(frames)]
    Show(u32),
}

/// the title safe and action safe frames over the picture, with a choice of which to show.
#[component]
pub fn SafeAreaOverlay(props: SafeAreaOverlayProps, cx: Scope<SafeAreaOverlayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(0u32);
            let look = move || match props.variant.get() { SafeAreaOverlayVariant::Bracket => FrameVariant::Bracket, SafeAreaOverlayVariant::Ruler => FrameVariant::Ruler };
            let action = move || SharedString::from(if shown.get() < 2 { copy::SA_ACTION() } else { SharedString::default() });
            let title = move || SharedString::from(if shown.get() % 2 == 0 && shown.get() < 3 { copy::SA_TITLE() } else { SharedString::default() });
            stack().variant(StackVariant::Column)
                .child(
                    aspect_ratio().ratio(props.ratio).label(copy::SA_RATIO()).variant(AspectRatioVariant::Frame)
                        .child(
                            frame().tag(Prop::bind(action)).variant(Prop::bind(look))
                                .child(
                                    frame().tag(Prop::bind(title)).variant(Prop::bind(look))
                                        .child(
                                            image().src(props.src).alt(copy::SA_PICTURE()).ratio(props.ratio).variant(ImageVariant::Bleed)
                                        )
                                )
                        )
                )
                .child(
                    segmented_control().label(copy::SA_SHOW()).items(split(copy::SA_CHOICES())).value(Prop::bind(move || shown.get())).size(Size::Small).on_change(move |i: &u32| { shown.set(*i); cx.emit(SafeAreaOverlayEvent::Show(*i)) })
                )
        })
    })
}
