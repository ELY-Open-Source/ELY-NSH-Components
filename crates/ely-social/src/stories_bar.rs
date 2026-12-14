//! 1872 StoriesBar: the stories along the top of a feed: an add key for your own, then each person's avatar and name, a lamp on those not yet seen. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CaptionVariant, IconButtonVariant, IconGlyph, LedIndicatorVariant, Size, StackVariant, avatar, button, caption, icon_button, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StoriesBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StoriesBarProps {
    /// The people with stories.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The indexes of the stories not yet seen.
    #[prop(default)]
    pub unseen: Prop<Vec<u32>>,
    /// Round or square avatars.
    #[prop(default)]
    pub variant: Prop<StoriesBarVariant>,
}

/// The looks of [`StoriesBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StoriesBarVariant {
    /// Round avatars.
    #[default]
    Round,
    /// Square avatars.
    Square,
}

/// What a [`StoriesBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StoriesBarEvent {
    /// A story was opened.
    #[args(story)]
    Open(u32),
    /// The add key was pressed.
    Add,
}

/// the stories along the top of a feed: an add key for your own, then each person's avatar and name, a lamp on those not yet seen.
#[component]
pub fn StoriesBar(props: StoriesBarProps, cx: Scope<StoriesBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { StoriesBarVariant::Round => AvatarVariant::Round, StoriesBarVariant::Square => AvatarVariant::Square };
            let rings = dynamic(move || stack().variant(StackVariant::Row).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
              stack().variant(StackVariant::Column)
                .child(avatar().name(n.clone()).variant(look()).size(Size::Large))
                .child(led_indicator().label(n.clone()).lit(props.unseen.with(|u| u.contains(&i))).on(copy::SR_NEW()).off(copy::SR_SEEN()).variant(LedIndicatorVariant::Accent).size(Size::Small))
                .child(button().label(n).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(StoriesBarEvent::Open(i)))) })).into_element());
            stack().variant(StackVariant::Row)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            icon_button().glyph(IconGlyph::Plus).label(copy::SR_ADD()).variant(IconButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(StoriesBarEvent::Add))
                        )
                        .child(
                            caption().text(copy::SR_YOURS()).variant(CaptionVariant::Note)
                        )
                )
                .child(
                    rings
                )
        })
    })
}
