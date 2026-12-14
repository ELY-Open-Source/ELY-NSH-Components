//! 1878 NewPostsPill: the pill that drops in over a feed when new posts wait: the newest authors' avatars, the count, and an up arrow that brings them in. (compose 514165b9)

use ely_nsh_base::{AvatarGroupVariant, ButtonVariant, IconGlyph, IconVariant, Size, StackVariant, avatar_group, button, icon, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NewPostsPill`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NewPostsPillProps {
    /// How many new posts wait; 0 hides the count.
    #[prop(default)]
    pub count: Prop<u32>,
    /// Who wrote the newest ones.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// A primary or accent pill.
    #[prop(default)]
    pub variant: Prop<NewPostsPillVariant>,
}

/// The looks of [`NewPostsPill`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NewPostsPillVariant {
    /// A primary pill.
    #[default]
    Primary,
    /// An accent pill.
    Accent,
}

/// What a [`NewPostsPill`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NewPostsPillEvent {
    /// The new posts were brought in.
    Reveal,
}

/// the pill that drops in over a feed when new posts wait: the newest authors' avatars, the count, and an up arrow that brings them in.
#[component]
pub fn NewPostsPill(props: NewPostsPillProps, cx: Scope<NewPostsPillEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    avatar_group().names(props.authors).label(copy::NP_AUTHORS()).max(3u32).overflow(copy::NP_OVERFLOW()).more(copy::NP_MORE()).variant(AvatarGroupVariant::Stack).size(Size::Small)
                )
                .child(
                    icon().glyph(IconGlyph::ChevronUp).variant(IconVariant::Current).size(Size::Small)
                )
                .child(
                    button().size(Size::Small)
                        .label(Prop::bind(move || SharedString::from(copy::NP_LABEL().replace("{n}", &props.count.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { NewPostsPillVariant::Primary => ButtonVariant::Primary, NewPostsPillVariant::Accent => ButtonVariant::Accent }))
                        .on_press(move || cx.emit(NewPostsPillEvent::Reveal))
                )
        })
    })
}
