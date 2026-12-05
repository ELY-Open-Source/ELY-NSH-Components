//! VideoFrame: a clip at a fixed ratio, with play, the time in monospace and a hairline of how far it has played.

use nsh_base::theme;
use nsh_core::{
    element::{TransformKind, VideoInfo, VideoProgress},
    prelude::*,
};

use super::{
    glyph::Glyph,
    icon_button::icon_button,
    image::held,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size},
    typography::{body, label},
};
use crate::headless::motion::{RANGE_MS, animate, ease_out};

/// The props of [`VideoFrame`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VideoFrameProps {
    /// The clip's URL or `asset:/` URI.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The uppercase name above it; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Width over height.
    #[prop(default = 1.777_777_8)]
    pub ratio: Prop<f32>,
}

/// The events of a [`VideoFrame`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoFrameEvent {
    /// It played to its end.
    End,
}

/// Seconds as `m:ss`, held at 0 for times that are no time.
pub fn timecode(seconds: f32) -> String {
    let s = if seconds.is_finite() {
        seconds.max(0.0) as u32
    } else {
        0
    };
    format!("{}:{:02}", s / 60, s % 60)
}

/// Progress events every 250 ms; the hairline eases between them on the UI thread over the longest motion step.
const PROGRESS_MS: f32 = 250.0;

/// Paused at first; play and pause toggle it, Play after the end seeks to the start and plays, the hairline and time follow the clip; a clip that fails logs an error and shows its name on the muted ground.
#[component]
pub fn VideoFrame(props: VideoFrameProps, cx: Scope<VideoFrameEvent>) -> impl IntoElement {
    let paused = signal(true);
    let ended = signal(false);
    let failed = signal(false);
    let player = element_ref();
    let (now, length) = (signal(0.0_f32), signal(0.0_f32));
    let played = animated_value(0.0);
    effect(move || {
        let _ = props.src.get();
        failed.set(false);
        ended.set(false);
        paused.set(true);
        now.set(0.0);
        length.set(0.0);
        played.set(0.0);
    });
    let follow = move |p: &VideoProgress| {
        now.set(p.current_time);
        length.set(p.duration);
        let share = if p.duration > 0.0 {
            (p.current_time / p.duration).clamp(0.0, 1.0)
        } else {
            0.0
        };
        animate(played, share, *RANGE_MS.end(), ease_out());
    };
    let clip = nsh_core::prelude::video(move || props.src.get().to_string())
        .paused(paused)
        .element_ref(&player)
        .progress_interval(PROGRESS_MS)
        .absolute()
        .inset_0()
        .accessibility_elements_hidden(true)
        .on_load(move |info: &VideoInfo| length.set(info.duration))
        .on_progress(follow)
        .on_end(move || {
            now.set(length.get_untracked());
            animate(played, 1.0, *RANGE_MS.end(), ease_out());
            paused.set(true);
            ended.set(true);
            cx.emit(VideoFrameEvent::End);
        })
        .on_error(move |message: &str| {
            log::error!(target: "ely_nsh::video", "{:?} failed to play: {message}", props.label.get_untracked());
            failed.set(true);
        });
    let frame = view()
        .relative()
        .w_full()
        .overflow_hidden()
        .rounded(RADIUS)
        .bg(move || theme().muted)
        .aspect_ratio(move || held(props.ratio.get()))
        .child(when(move || !failed.get(), move || clip.clone()))
        .child(when(failed, move || {
            view()
                .absolute()
                .inset_0()
                .items_center()
                .justify_center()
                .child(body(props.label))
        }));
    let rail = view()
        .relative()
        .flex_1()
        .h(px(4.0))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .overflow_hidden()
        .child(
            view()
                .absolute()
                .inset_0()
                .bg(move || theme().primary)
                .origin_left()
                .bind_transform(TransformKind::ScaleX, &played),
        );
    let time = text(move || {
        SharedString::from(format!(
            "{} / {}",
            timecode(now.get()),
            timecode(length.get())
        ))
    })
    .font_family(FONT_MONO.family)
    .tabular_nums()
    .text_size(px(12.0))
    .text_color(move || theme().muted_foreground);
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w_full()
        .role(AccessibilityRole::None)
        .child(label(props.label))
        .child(frame)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(SPACE_SMALL)
                .child(
                    icon_button()
                        .glyph(move || {
                            if paused.get() {
                                Glyph::Play
                            } else {
                                Glyph::Pause
                            }
                        })
                        .size(Size::Small)
                        .disabled(failed)
                        .on_press(move || {
                            if ended.get_untracked() {
                                ended.set(false);
                                player.seek(0.0);
                                now.set(0.0);
                                played.set(0.0);
                                paused.set(false);
                            } else {
                                paused.set(!paused.get_untracked());
                            }
                        }),
                )
                .child(rail)
                .child(time),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_as_minutes_and_seconds() {
        assert_eq!(timecode(0.0), "0:00");
        assert_eq!(timecode(65.9), "1:05");
        assert_eq!(timecode(f32::NAN), "0:00");
        assert_eq!(timecode(-3.0), "0:00");
    }

    #[test]
    fn progress_eases_within_the_motion_range() {
        assert!(*RANGE_MS.end() <= PROGRESS_MS);
    }
}
