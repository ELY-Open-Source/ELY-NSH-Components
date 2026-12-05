//! Switch: an on/off setting that acts at once; RockerSwitch and PowerToggle are its physical aliases.

use std::f32::consts::PI;

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    form_field::named,
    resolve,
    tokens::{FONT_MONO, FONT_SANS, LINE, RADIUS, Size, WEIGHT_BODY, WEIGHT_LABEL, focus_ring},
};
use crate::{alias, copy, headless::motion::QUICK_MS};

/// The look of a [`Switch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SwitchVariant {
    /// A hairline track whose square thumb slides to the accent side.
    #[default]
    Default,
    /// Two printed halves, off and on; the pressed half sinks and its word lights (RockerSwitch).
    Rocker,
    /// A square key with the power mark and an LED above it that lights while on (PowerToggle).
    Power,
}

/// The props of [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// The text after it; also what screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// On or off; the app owns it and hears `onChange`.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<SwitchVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// A press (or Space) asks for the other state.
    #[args(checked)]
    Change(bool),
}

/// Track width and height, and text size, per step; the thumb travels width - height.
pub(crate) fn metrics(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (28.0, 16.0, 12.0),
        Size::Default => (36.0, 20.0, 14.0),
        Size::Large => (44.0, 24.0, 16.0),
    }
}

/// The power mark: an open ring with a stroke through its gap.
fn power(side: f32, ink: Hsla) -> Painter {
    let c = side / 2.0;
    let r = side * 0.32;
    Painter::new()
        .line_width(LINE)
        .stroke_color(ink)
        .begin_path()
        .arc(c, c, r, -PI / 2.0 + 0.6, 3.0 * PI / 2.0 - 0.6)
        .move_to(c, c - r - 2.0)
        .line_to(c, c - 1.0)
        .stroke()
}

/// One Tab stop on NSH's switch (Space or Return toggles, screen readers hear on or off).
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let variant = props.variant.get_untracked();
    let on = move || props.checked.get();
    let metric = move || metrics(props.size.get());
    let caption = text(props.label)
        .font_family(FONT_SANS.family)
        .font_weight(WEIGHT_BODY)
        .text_size(move || px(metric().2))
        .text_color(move || theme().foreground);
    let face: AnyElement = match variant {
        SwitchVariant::Default => view()
            .w(move || px(metric().0))
            .h(move || px(metric().1))
            .p(px(2.0))
            .rounded(px(4.0))
            .border(LINE)
            .border_color(move || {
                if on() {
                    theme().primary
                } else {
                    theme().border
                }
            })
            .bg(move || if on() { theme().primary } else { theme().muted })
            .transition_colors()
            .duration(QUICK_MS)
            .child(
                view()
                    .size(move || px(metric().1 - 6.0))
                    .rounded(px(2.0))
                    .bg(move || {
                        if on() {
                            theme().primary_foreground
                        } else {
                            theme().muted_foreground
                        }
                    })
                    .translate_x(move || px(if on() { metric().0 - metric().1 } else { 0.0 }))
                    .transition_all()
                    .duration(QUICK_MS),
            )
            .into_element(),
        SwitchVariant::Rocker => {
            let half = move |lit: bool, word: &'static str| {
                let active = move || on() == lit;
                view()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .bg(move || {
                        if active() {
                            theme().muted
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .translate_y(move || px(if active() { 1.0 } else { 0.0 }))
                    .transition_all()
                    .duration(QUICK_MS)
                    .flex_row()
                    .gap(px(4.0))
                    .child(when(
                        move || lit && active(),
                        || view().size(px(4.0)).bg(move || theme().primary),
                    ))
                    .child(
                        text(word)
                            .font_family(FONT_MONO.family)
                            .font_weight(WEIGHT_LABEL)
                            .text_size(move || px(metric().2 - 2.0))
                            .text_color(move || {
                                if active() {
                                    theme().foreground
                                } else {
                                    theme().muted_foreground
                                }
                            }),
                    )
            };
            view()
                .flex_row()
                .w(move || px(metric().0 * 2.0))
                .h(move || px(metric().1 + 12.0))
                .rounded(RADIUS)
                .border(LINE)
                .border_color(move || theme().border)
                .overflow_hidden()
                .child(half(false, copy::SWITCH_OFF))
                .child(view().w(LINE).bg(move || theme().border))
                .child(half(true, copy::SWITCH_ON))
                .into_element()
        }
        SwitchVariant::Power => {
            let side = move || metric().1 * 2.0;
            view()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .child(
                    view()
                        .size(px(4.0))
                        .bg(move || {
                            if on() {
                                theme().primary
                            } else {
                                theme().border
                            }
                        })
                        .transition_colors()
                        .duration(QUICK_MS),
                )
                .child(
                    view()
                        .size(move || px(side()))
                        .items_center()
                        .justify_center()
                        .rounded(RADIUS)
                        .border(LINE)
                        .border_color(move || {
                            if on() {
                                theme().foreground
                            } else {
                                theme().border
                            }
                        })
                        .translate_y(move || px(if on() { 1.0 } else { 0.0 }))
                        .transition_all()
                        .duration(QUICK_MS)
                        .child(
                            canvas(move || {
                                let ink = if on() {
                                    theme().foreground
                                } else {
                                    theme().muted_foreground
                                };
                                power(side() * 0.6, resolve(ink))
                            })
                            .size(move || px(side() * 0.6)),
                        ),
                )
                .into_element()
        }
    };
    let control = nsh_base::switch()
        .checked(on)
        .disabled(props.disabled)
        .accessibility_label(move || Some(spoken()))
        .on_change(move |next: &bool| cx.emit(SwitchEvent::Change(*next)))
        .track_class(Some(SharedString::from("hidden")))
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .focus(focus_ring)
        .child(face)
        .child(caption);
    touch_target(control)
}

alias!(
    Switch,
    SwitchVariant::Rocker,
    #[doc = "A rocker: printed off and on halves, the pressed half sunk."]
    RockerSwitch
);

alias!(
    Switch,
    SwitchVariant::Power,
    #[doc = "A power key: the power mark, an LED above it while on."]
    PowerToggle
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let (w, h, _) = metrics(size);
            assert_eq!([w % 4.0, h % 4.0], [0.0, 0.0]);
        }
    }
}
