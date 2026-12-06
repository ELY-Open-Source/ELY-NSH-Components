//! Carousel: pictures side by side, one in view; a swipe, the arrows, Left and Right or a page dot move the track on the UI thread.

use nsh_base::theme;
use nsh_core::{element::TransformKind, prelude::*};

use super::{
    glyph::Glyph,
    icon_button::icon_button,
    image::image,
    lightbox::LightboxImage,
    step_indicator::{StepIndicatorVariant, step_indicator},
    tokens::{RADIUS, SPACE_SMALL, Size, focus_ring},
    typography::{body, label},
};
use crate::{
    copy,
    headless::{
        keys::bind_while,
        motion::{ENTER_MS, animate, ease_out},
    },
};

/// The props of [`Carousel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The pictures, in order.
    #[prop(default)]
    pub slides: Prop<Vec<LightboxImage>>,
    /// The picture in view, from 0; the app owns it and hears `onChange`.
    #[prop(default)]
    pub index: Prop<u32>,
    /// Small, default or large captions and arrows.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`Carousel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    /// A swipe, an arrow, a key or a dot asked for another picture, by its place from 0.
    Change(u32),
}

/// A swipe past this share of the width moves one picture.
const SWIPE: f32 = 0.2;

/// Where slide `at` of `total` is, as screen readers hear it.
fn position(at: usize, total: usize) -> String {
    copy::CAROUSEL_SLIDE
        .replace("{n}", &(at + 1).to_string())
        .replace("{m}", &total.to_string())
}

/// The picture a swipe ending `moved` points from `at` asks for, held to the pictures there are.
pub fn swiped(at: u32, total: usize, moved: f32, width: f32) -> u32 {
    let last = total.saturating_sub(1) as u32;
    if width <= 0.0 {
        at
    } else if moved < -width * SWIPE {
        (at + 1).min(last)
    } else if moved > width * SWIPE {
        at.saturating_sub(1)
    } else {
        at
    }
}

/// The track eases to the app's picture over 200 ms (at once under reduced motion); a swipe or step the app does not keep eases back once it has answered.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let total = move || props.slides.with(|s| s.len());
    let at = move || props.index.get().min(total().saturating_sub(1) as u32);
    let width = signal(0.0_f32);
    let offset = animated_value(0.0);
    let focused = signal(false);
    let rest = move || -(at() as f32) * width.get_untracked();
    effect(move || {
        let to = -(at() as f32) * width.get();
        untracked(|| animate(offset, to, ENTER_MS, ease_out()));
    });
    let ask = move |to: u32| {
        if to != at() {
            cx.emit(CarouselEvent::Change(to));
        }
        after_answer(move || {
            animate(offset, rest(), ENTER_MS, ease_out());
        });
    };
    let step = move |by: i32| {
        let to = (at() as i32 + by).clamp(0, total().saturating_sub(1) as i32) as u32;
        ask(to);
    };
    bind_while(move || focused.get(), &[("right", 1), ("left", -1)], step);
    let slide = move |i: usize, s: LightboxImage| {
        let shown = move || at() as usize == i;
        view()
            .flex_col()
            .flex_shrink_0()
            .gap(SPACE_SMALL)
            .w(move || px(width.get()))
            .accessibility_elements_hidden(move || !shown())
            .label(SharedString::from(format!(
                "{}, {}",
                position(i, total()),
                s.caption
            )))
            .child(
                image()
                    .src(s.src.clone())
                    .alt(s.caption.clone())
                    .ratio(1.5)
                    .size(Size::Large),
            )
            .child(body(s.caption.clone()))
    };
    let track = view()
        .flex_row()
        .bind_transform(TransformKind::TranslateX, &offset)
        .child(dynamic(move || {
            view().flex_row().children(
                props
                    .slides
                    .get()
                    .into_iter()
                    .enumerate()
                    .map(|(i, s)| slide(i, s))
                    .collect::<Vec<_>>(),
            )
        }));
    let viewport = view()
        .w_full()
        .overflow_hidden()
        .rounded(RADIUS)
        .focusable(true)
        .focus(focus_ring)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .pan_values(Some(&offset), None)
        .on_pan_end(move |e: &PanEvent| {
            if e.cancelled {
                animate(offset, rest(), ENTER_MS, ease_out());
            } else {
                ask(swiped(
                    at(),
                    total(),
                    e.translation.x.0,
                    width.get_untracked(),
                ))
            }
        })
        .child(track);
    let arrow = move |glyph: Glyph, name: &'static str, by: i32| {
        icon_button()
            .glyph(glyph)
            .label(SharedString::from(name))
            .size(props.size)
            .disabled(move || {
                let to = at() as i32 + by;
                to < 0 || to >= total() as i32
            })
            .on_press(move || step(by))
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w_full()
        .child(label(props.label))
        .child(viewport)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(arrow(Glyph::ChevronLeft, copy::CAROUSEL_PREVIOUS, -1))
                .child(
                    view().flex_1().min_w_0().items_center().child(
                        step_indicator()
                            .variant(StepIndicatorVariant::Dots)
                            .count(move || total() as u32)
                            .current(move || at() + 1)
                            .on_select(move |n: &u32| ask(n.saturating_sub(1))),
                    ),
                )
                .child(arrow(Glyph::ChevronRight, copy::CAROUSEL_NEXT, 1)),
        )
        .text_color(move || theme().foreground)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swipe_past_a_fifth_moves_one_picture_within_the_ends() {
        assert_eq!(swiped(0, 3, -100.0, 300.0), 1);
        assert_eq!(swiped(1, 3, 100.0, 300.0), 0);
        assert_eq!(swiped(1, 3, 40.0, 300.0), 1);
        assert_eq!(swiped(2, 3, -200.0, 300.0), 2);
        assert_eq!(swiped(0, 3, 200.0, 300.0), 0);
        assert_eq!(swiped(0, 0, -200.0, 300.0), 0);
        assert_eq!(swiped(1, 3, -200.0, 0.0), 1);
    }
}
