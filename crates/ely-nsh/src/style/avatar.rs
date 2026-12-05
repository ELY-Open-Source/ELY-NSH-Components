//! Avatar: a person's picture in a small square, their initials in monospace until it loads or when it fails.

use nsh_core::{element::ImageSrc, prelude::*};

use super::tokens::Size;

/// The props of [`Avatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// The picture; without one the initials show.
    pub src: Prop<Option<ImageSrc>>,
    /// The person's name: what screen readers say, and the initials.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The side and initials' type classes of a size.
pub fn classes(size: Size) -> &'static str {
    match size {
        Size::Small => "w-6 h-6 text-[10px]",
        Size::Default => "w-8 h-8 text-xs",
        Size::Large => "w-12 h-12 text-sm",
    }
}

/// NSH's avatar owns loading, the initials and the image role; this sets a square of 4 pt corners on the muted ground.
#[component]
pub fn Avatar(props: AvatarProps) -> impl IntoElement {
    nsh_base::avatar()
        .src(move || props.src.get())
        .name(move || Some(props.name.get()))
        .app_class(move || {
            Some(SharedString::from(format!(
                "{} shrink-0 overflow-hidden rounded-[4px] bg-muted",
                classes(props.size.get())
            )))
        })
        .image_class(Some(SharedString::from(
            "object-cover transition-opacity duration-[160ms]",
        )))
        .fallback_class(Some(SharedString::from(
            "flex items-center justify-center font-mono tabular-nums text-foreground",
        )))
}
