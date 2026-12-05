//! Logo: the app's mark at a fixed height, its picture or its name set as a bold uppercase wordmark.

use nsh_base::theme;
use nsh_core::{ResizeMode, element::ImageSrc, prelude::*};

use super::tokens::{FONT_SANS, LABEL_TRACKING, Size, WEIGHT_TITLE};

/// The props of [`Logo`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LogoProps {
    /// The mark's picture; without one the name shows as a wordmark.
    pub src: Prop<Option<ImageSrc>>,
    /// The name: the wordmark, and what screen readers say.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The mark's height.
pub fn height(size: Size) -> f32 {
    match size {
        Size::Small => 16.0,
        Size::Default => 24.0,
        Size::Large => 32.0,
    }
}

/// The wordmark's type size.
pub fn wordmark(size: Size) -> f32 {
    match size {
        Size::Small => 12.0,
        Size::Default => 16.0,
        Size::Large => 24.0,
    }
}

/// A picture keeps its own proportions at the height; a failed one logs an error and the wordmark shows.
#[component]
pub fn Logo(props: LogoProps) -> impl IntoElement {
    let height = move || height(props.size.get());
    let ratio = signal(1.0_f32);
    let failed = signal(false);
    effect(move || {
        let _ = props.src.get();
        failed.set(false);
    });
    view()
        .self_start()
        .role(AccessibilityRole::Image)
        .label(props.name)
        .child(dynamic(move || match props.src.get().filter(|_| !failed.get()) {
            Some(src) => nsh_core::prelude::image(src)
                .h(move || px(height()))
                .w(move || px(height() * ratio.get()))
                .object_fit(ResizeMode::Contain)
                .accessibility_elements_hidden(true)
                .on_load(move |s: &nsh_core::geometry::Size<DevicePixels>| {
                    if s.height.0 > 0 {
                        ratio.set(s.width.0 as f32 / s.height.0 as f32);
                    }
                })
                .on_error(move |message: &str| {
                    log::error!(target: "ely_nsh::logo", "{:?} mark failed to load: {message}", props.name.get_untracked());
                    failed.set(true);
                })
                .into_element(),
            None => text(props.name)
                .uppercase()
                .font_family(FONT_SANS.family)
                .font_weight(WEIGHT_TITLE)
                .text_size(move || px(wordmark(props.size.get())))
                .line_height(move || px(height()))
                .letter_spacing(move || px(wordmark(props.size.get()) * LABEL_TRACKING))
                .text_color(move || theme().foreground)
                .accessibility_elements_hidden(true)
                .into_element(),
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_and_wordmark_sizes_sit_on_the_grid() {
        for s in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(height(s) % 4.0, 0.0);
            assert_eq!(wordmark(s) % 4.0, 0.0);
            assert!(wordmark(s) < height(s));
        }
    }
}
