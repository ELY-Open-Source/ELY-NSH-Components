//! ImageGallery: square pictures filling the library Grid's cells; a press opens the library Lightbox at that picture.

use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    grid::grid,
    image::image,
    lightbox::{LightboxImage, lightbox},
    tokens::{RADIUS, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::{copy, headless::motion::QUICK_MS};

/// The props of [`ImageGallery`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageGalleryProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The pictures, in order.
    #[prop(default)]
    pub images: Prop<Vec<LightboxImage>>,
    /// Columns on desktops, 1 to 12 (two at most off the desktop).
    #[prop(default = 3)]
    pub columns: Prop<u16>,
    /// The gap: 12, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What screen readers call the thumbnail of `caption`.
fn opener(caption: &str) -> String {
    copy::GALLERY_OPEN.replace("{title}", caption)
}

/// The gallery owns which picture the Lightbox shows and whether it is open; closing returns focus to the platform's last focus.
#[component]
pub fn ImageGallery(props: ImageGalleryProps) -> impl IntoElement {
    let (open, at) = (signal(false), signal(0_u32));
    let thumb = move |i: usize, s: LightboxImage| {
        touch_target(
            view()
                .w_full()
                .rounded(RADIUS)
                .overflow_hidden()
                .role(AccessibilityRole::Button)
                .focusable(true)
                .label(SharedString::from(opener(&s.caption)))
                .transition_opacity()
                .duration(QUICK_MS)
                .focus(focus_ring)
                .on_press(move || {
                    at.set(i as u32);
                    open.set(true);
                })
                .child(
                    view()
                        .w_full()
                        .accessibility_elements_hidden(true)
                        .child(image().src(s.src.clone()).alt(s.caption.clone()).ratio(1.0)),
                ),
        )
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w_full()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(label(props.label))
        .child(dynamic(move || {
            grid().columns(props.columns).size(props.size).children(
                props
                    .images
                    .get()
                    .into_iter()
                    .enumerate()
                    .map(|(i, s)| thumb(i, s))
                    .collect::<Vec<_>>(),
            )
        }))
        .child(
            lightbox()
                .open(open)
                .images(props.images)
                .index(at)
                .on_change(move |i: &u32| at.set(*i))
                .on_close(move || open.set(false)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnails_name_their_picture() {
        let said = opener("Knob");
        assert!(said.contains("Knob") && !said.contains('{'), "{said}");
    }
}
