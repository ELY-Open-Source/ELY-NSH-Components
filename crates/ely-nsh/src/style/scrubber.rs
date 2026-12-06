//! Scrubber: a seek rail dragged on the UI thread, its time in monospace; VolumeControl adds a mute key and reads a share.

use nsh_base::theme;
use nsh_core::{
    AccessibilityValue,
    element::{TransformKind, is_desktop},
    geometry::Axis,
    prelude::*,
};

use super::{
    adapt::TOUCH_TARGET,
    audio_player::spoken_time,
    glyph::Glyph,
    icon_button::icon_button,
    tokens::{FONT_MONO, LINE, SPACE_SMALL, Size, focus_ring},
    video_frame::timecode,
};
use crate::{alias, copy, headless::drag::DragModel, headless::range::ValueRange};

/// The look of a [`Scrubber`]; fixed when it mounts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScrubberVariant {
    /// A seek rail from 0 to `max` seconds, the time beside it.
    #[default]
    Default,
    /// A mute key, a rail from 0 to `max` and the level in percent (VolumeControl).
    Volume,
}

/// The props of [`Scrubber`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrubberProps {
    /// What screen readers call the rail; Position or Volume when empty.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Where it stands; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The far end: the length in seconds, or the loudest level; 0 while unknown.
    #[prop(default)]
    pub max: Prop<f64>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ScrubberVariant>,
    /// Small, default or large rail.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No seeking; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Scrubber`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrubberEvent {
    /// The rail settled on a new value (a drag ends, a key, an assistive step, or the mute key).
    Change(f64),
}

/// The cap, square.
const CAP: f32 = 12.0;

/// The rail's thickness and its hit height on a desktop.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (2.0, 20.0),
        Size::Default => (4.0, 24.0),
        Size::Large => (6.0, 32.0),
    }
}

/// A volume level as whole percent of `max`.
pub fn percent(value: f64, max: f64) -> u32 {
    if max > 0.0 {
        ((value / max).clamp(0.0, 1.0) * 100.0).round() as u32
    } else {
        0
    }
}

/// Follows `value` with eased motion; dragging tracks the pointer on the UI thread and reports once it settles.
#[component]
pub fn Scrubber(props: ScrubberProps, cx: Scope<ScrubberEvent>) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let volume = variant == ScrubberVariant::Volume;
    let (thick, hit) = metrics(props.size.get_untracked());
    let travel = signal(1.0_f32);
    let range = move || ValueRange::new(0.0, props.max.get().max(0.0), 0.0);
    let span = move || travel.get().max(1.0);
    let model = DragModel::new(
        Axis::Horizontal,
        untracked(range),
        untracked(span),
        props.value.get_untracked(),
    );
    let blocked = move || {
        let max = props.max.get();
        props.disabled.get() || !max.is_finite() || max <= 0.0
    };
    let name = move || {
        let given = props.label.get();
        if !given.is_empty() {
            given
        } else if volume {
            copy::VOLUME_LABEL.into()
        } else {
            copy::PLAYER_SEEK.into()
        }
    };
    let fill = dynamic(move || {
        let (r, t) = (range(), span());
        view()
            .absolute()
            .inset_0()
            .bg(move || theme().primary)
            .origin_left()
            .bind_transform(TransformKind::ScaleX, &model.fraction(r, t))
    });
    // The cap follows the clamped fraction, so a pan past either end stops it at the rail's end.
    let cap = dynamic(move || {
        let (r, t) = (range(), span());
        view()
            .absolute()
            .left(px(-CAP / 2.0))
            .w(px(CAP))
            .h(px(CAP))
            .rounded(px(2.0))
            .border(LINE)
            .border_color(move || theme().foreground)
            .bg(move || theme().background)
            .bind_transform(
                TransformKind::TranslateX,
                &model.fraction(r, t).interpolate(&[0.0, 1.0], &[0.0, t]),
            )
            .bind_transform(
                TransformKind::ScaleX,
                &model.held.interpolate(&[0.0, 1.0], &[1.0, 1.333]),
            )
            .bind_transform(
                TransformKind::ScaleY,
                &model.held.interpolate(&[0.0, 1.0], &[1.0, 1.333]),
            )
    });
    let rail = model
        .bind(
            view()
                .relative()
                .flex_1()
                .min_w(px(48.0))
                .h(if is_desktop() { px(hit) } else { TOUCH_TARGET })
                .justify_center()
                .rounded(px(4.0))
                .focus(focus_ring)
                .on_layout(move |b: &Bounds<Points>| travel.set(b.size.width.0))
                .child(
                    view()
                        .relative()
                        .w_full()
                        .h(px(thick))
                        .rounded(px(thick / 2.0))
                        .bg(move || theme().border)
                        .overflow_hidden()
                        .child(fill),
                )
                .child(view().absolute().inset_0().justify_center().child(cap)),
            range,
            span,
            name,
            move || props.value.get(),
            blocked,
            move |to| cx.emit(ScrubberEvent::Change(to)),
        )
        .accessibility_value(move || {
            let r = range();
            let (now, max) = (model.current.get(), r.max());
            Some(AccessibilityValue {
                min: Some(r.min() as f32),
                max: Some(r.max() as f32),
                now: Some(now as f32),
                text: Some(if volume {
                    format!("{}%", percent(now, max)).into()
                } else {
                    spoken_time(now as f32, max as f32).into()
                }),
            })
        });
    let shown = move || {
        let max = range().max();
        let now = props.value.get();
        (
            if now.is_finite() {
                now.clamp(0.0, max)
            } else {
                0.0
            },
            max,
        )
    };
    // Sized for the widest text the current maximum gives, so a growing readout never narrows the rail.
    let readout = text(move || {
        let (now, max) = shown();
        SharedString::from(if volume {
            format!("{:>3}%", percent(now, max))
        } else {
            format!("{} / {}", timecode(now as f32), timecode(max as f32))
        })
    })
    .w(move || {
        let chars = if volume {
            4
        } else {
            2 * timecode(shown().1 as f32).chars().count() + 3
        };
        px(chars as f32 * 12.0 * 0.6)
    })
    .flex_none()
    .font_family(FONT_MONO.family)
    .tabular_nums()
    .text_size(px(12.0))
    .text_color(move || theme().muted_foreground)
    .accessibility_elements_hidden(true);
    let last = signal(props.max.get_untracked().max(0.0));
    let mute = volume.then(|| {
        let silent = move || props.value.get() <= 0.0;
        icon_button()
            .glyph(move || {
                if silent() {
                    Glyph::SpeakerOff
                } else {
                    Glyph::Speaker
                }
            })
            .size(Size::Small)
            .disabled(blocked)
            .on_press(move || {
                let now = props.value.get_untracked();
                if now > 0.0 {
                    last.set(now);
                    cx.emit(ScrubberEvent::Change(0.0));
                } else {
                    let back = last.get_untracked();
                    let max = props.max.get_untracked();
                    cx.emit(ScrubberEvent::Change(if back > 0.0 {
                        back.min(max)
                    } else {
                        max
                    }));
                }
            })
    });
    view()
        .flex_row()
        .items_center()
        .gap(SPACE_SMALL)
        .w_full()
        .opacity(move || if props.disabled.get() { 0.5_f32 } else { 1.0 })
        .children(mute)
        .child(rail)
        .child(readout)
        .into_element()
}

alias!(
    Scrubber,
    ScrubberVariant::Volume,
    #[doc = "A mute key, a level rail and the level in percent."]
    VolumeControl
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_reads_whole_percent_of_its_max() {
        assert_eq!(percent(0.5, 1.0), 50);
        assert_eq!(percent(2.0, 1.0), 100);
        assert_eq!(percent(0.3, 0.0), 0);
    }
}
