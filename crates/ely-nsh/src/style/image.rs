//! Image: a picture at a fixed ratio on the muted ground while it loads; Thumbnail is its small square look.

use nsh_base::theme;
use nsh_core::{ResizeMode, element::ImageSrc, prelude::*};

use super::{
    tokens::{LINE, RADIUS, Size},
    typography::body,
};
use crate::{alias, headless::motion::SETTLE_MS};

/// The look of an [`Image`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImageVariant {
    /// As wide as its place, at `ratio`.
    #[default]
    Default,
    /// A small square crop with a hairline frame (Thumbnail).
    Thumbnail,
}

/// The props of [`Image`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageProps {
    /// The picture: a URL, an `asset:/` URI, a `data:` URI or an imported image.
    pub src: Prop<Option<ImageSrc>>,
    /// What screen readers say; it also shows if the picture fails.
    #[prop(default)]
    pub alt: Prop<SharedString>,
    /// Width over height; the picture covers it.
    #[prop(default = 1.5)]
    pub ratio: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ImageVariant>,
    /// A thumbnail's side: small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// A thumbnail's side in points.
pub fn side(size: Size) -> f32 {
    match size {
        Size::Small => 48.0,
        Size::Default => 64.0,
        Size::Large => 96.0,
    }
}

/// A ratio held to something drawable: positive and finite, else square.
pub fn held(ratio: f32) -> f32 {
    if ratio.is_finite() && ratio > 0.0 {
        ratio
    } else {
        1.0
    }
}

/// The picture fades in over 160 ms once loaded; a failed load logs an error and shows the alt text on the muted ground.
#[component]
pub fn Image(props: ImageProps) -> impl IntoElement {
    let thumb = move || props.variant.get() == ImageVariant::Thumbnail;
    let failed = signal(false);
    effect(move || {
        let _ = props.src.get();
        failed.set(false);
    });
    let frame = view()
        .relative()
        .overflow_hidden()
        .rounded(RADIUS)
        .bg(move || theme().muted)
        .role(AccessibilityRole::Image)
        .label(props.alt)
        .style_when(thumb, |s| s.border(LINE).border_color(theme().border))
        .w(move || {
            if thumb() {
                px(side(props.size.get())).into()
            } else {
                relative(1.0)
            }
        })
        .aspect_ratio(move || {
            if thumb() {
                1.0
            } else {
                held(props.ratio.get())
            }
        });
    frame
        .child(dynamic(move || {
            let src = props.src.get().filter(|_| !failed.get())?;
            Some(
                nsh_core::prelude::image(src)
                    .absolute()
                    .inset_0()
                    .object_fit(ResizeMode::Cover)
                    .fade_duration(SETTLE_MS)
                    .accessibility_elements_hidden(true)
                    .on_error(move |message: &str| {
                        log::error!(target: "ely_nsh::image", "{:?} failed to load: {message}", props.alt.get_untracked());
                        failed.set(true);
                    }),
            )
        }))
        .child(when(
            move || failed.get() && !thumb(),
            move || view().absolute().inset_0().items_center().justify_center().p(px(12.0)).child(body(props.alt)),
        ))
}

alias!(
    Image,
    ImageVariant::Thumbnail,
    #[doc = "A small square crop of a picture."]
    Thumbnail
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_sit_on_the_grid_and_odd_ratios_turn_square() {
        for s in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(side(s) % 4.0, 0.0);
        }
        assert_eq!(held(16.0 / 9.0), 16.0 / 9.0);
        assert_eq!(held(0.0), 1.0);
        assert_eq!(held(f32::NAN), 1.0);
    }
}
