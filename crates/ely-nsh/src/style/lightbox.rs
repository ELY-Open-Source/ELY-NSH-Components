//! Lightbox: pictures one at a time over the whole window, with their caption, place and arrows.

use nsh_base::theme;
use nsh_core::{element::ImageSrc, prelude::*};

use super::{
    dialog::{DialogVariant, dialog},
    glyph::Glyph,
    icon_button::icon_button,
    image::image,
    tokens::{SPACE_SMALL, Size},
    typography::{body, value},
};
use crate::{copy, headless::keys::bind_while};

/// One picture of a [`Lightbox`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct LightboxImage {
    /// The picture: a URL, an `asset:/` URI, a `data:` URI or an imported image.
    pub src: Option<ImageSrc>,
    /// Its caption, also its text alternative.
    pub caption: SharedString,
}

/// The props of [`Lightbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LightboxProps {
    /// Shown while true; the app owns it and hears `onClose`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The pictures, in order.
    #[prop(default)]
    pub images: Prop<Vec<LightboxImage>>,
    /// The picture shown, from 0; the app owns it and hears `onChange`.
    #[prop(default)]
    pub index: Prop<u32>,
}

/// The events of a [`Lightbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LightboxEvent {
    /// An arrow or Left/Right asked for another picture, by its place from 0.
    Change(u32),
    /// The close button, Escape or the back button asked it to close.
    Close,
}

/// The place of picture `at` (from 0) of `total`, as screen readers hear it.
fn position(at: u32, total: usize) -> String {
    copy::LIGHTBOX_POSITION
        .replace("{n}", &(at + 1).to_string())
        .replace("{total}", &total.to_string())
}

/// The library's full-window Dialog; the arrows stop at the first and last picture.
#[component]
pub fn Lightbox(props: LightboxProps, cx: Scope<LightboxEvent>) -> impl IntoElement {
    let total = move || props.images.with(|i| i.len());
    let at = move || props.index.get().min(total().saturating_sub(1) as u32);
    let shown = move || {
        props
            .images
            .with(|i| i.get(at() as usize).cloned().unwrap_or_default())
    };
    let go = move |step: i64| {
        let to = at() as i64 + step;
        if (0..total() as i64).contains(&to) {
            cx.emit(LightboxEvent::Change(to as u32));
        }
    };
    effect(move || {
        if props.open.get() && total() == 0 {
            log::error!("Lightbox: opened with no images");
        } else if props.open.get() && props.index.get() as usize >= total() {
            log::error!(
                "Lightbox: index {} is past {} images",
                props.index.get(),
                total()
            );
        }
    });
    // Bound only while open, not while the closed lightbox stays mounted for its exit.
    bind_while(move || props.open.get(), &[("left", -1), ("right", 1)], go);
    let stage = move || {
        view()
            .flex_col()
            .flex_1()
            .gap(SPACE_SMALL)
            .child(
                view().flex_1().items_center().justify_center().child(
                    image()
                        .src(move || shown().src)
                        .alt(move || shown().caption)
                        .size(Size::Large),
                ),
            )
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(SPACE_SMALL)
                    .child(
                        icon_button()
                            .glyph(Glyph::ChevronLeft)
                            .label(SharedString::from(copy::LIGHTBOX_PREVIOUS))
                            .disabled(move || at() == 0)
                            .on_press(move || go(-1)),
                    )
                    .child(
                        view()
                            .flex_1()
                            .gap(px(4.0))
                            .role(AccessibilityRole::Text)
                            .label(move || match total() {
                                0 => SharedString::default(),
                                n => SharedString::from(format!(
                                    "{}, {}",
                                    shown().caption,
                                    position(at(), n)
                                )),
                            })
                            .child(
                                body(move || shown().caption)
                                    .text_color(move || theme().foreground),
                            )
                            .child(
                                value(move || match total() {
                                    0 => SharedString::default(),
                                    n => SharedString::from(format!("{:02}/{:02}", at() + 1, n)),
                                })
                                .text_color(move || theme().muted_foreground),
                            ),
                    )
                    .child(
                        icon_button()
                            .glyph(Glyph::ChevronRight)
                            .label(SharedString::from(copy::LIGHTBOX_NEXT))
                            .disabled(move || at() as usize + 1 >= total())
                            .on_press(move || go(1)),
                    ),
            )
    };
    dialog()
        .open(props.open)
        .title(move || shown().caption)
        .variant(DialogVariant::Fullscreen)
        .on_close(move || cx.emit(LightboxEvent::Close))
        .child(stage())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_place_counts_from_one() {
        assert_eq!(position(0, 3), "Image 1 of 3");
    }
}
