//! AudioPlayer: a track's title, a scrubber dragged on the UI thread, its time in monospace and the transport; VideoPlayer adds the picture, MiniPlayer folds it into one row.

use nsh_base::theme;
use nsh_core::{
    AccessibilityValue,
    element::{TransformKind, VideoInfo, VideoProgress, is_desktop},
    geometry::Axis,
    prelude::*,
};

use super::{
    adapt::TOUCH_TARGET,
    glyph::Glyph,
    icon_button::{IconButtonVariant, icon_button},
    tokens::{FONT_MONO, LINE, RADIUS, SPACE, SPACE_SMALL, Size, focus_ring},
    typography::{body, title},
    video_frame::timecode,
};
use crate::{
    alias, copy,
    headless::{drag::DragModel, motion::QUICK_MS, range::ValueRange},
};

/// The look of an [`AudioPlayer`]; fixed when it mounts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AudioPlayerVariant {
    /// Title, scrubber, time and transport, no picture.
    #[default]
    Default,
    /// The picture at 16:9 above the same scrubber and transport (VideoPlayer).
    Video,
    /// One row: play, the title, the time and next, a hairline of how far it has played (MiniPlayer).
    Mini,
}

/// The props of [`AudioPlayer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AudioPlayerProps {
    /// The file's URL or `asset:/` URI.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The track's name; also what screen readers call the player.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Who made it, lighter under the title.
    #[prop(default)]
    pub artist: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AudioPlayerVariant>,
    /// Small, default or large title and play button.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of an [`AudioPlayer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AudioPlayerEvent {
    /// It played to its end.
    End,
    /// Previous was pressed.
    Previous,
    /// Next was pressed.
    Next,
}

/// Progress events every 250 ms; the scrubber eases between them on the UI thread.
const PROGRESS_MS: f32 = 250.0;
/// The scrubber's cap, square.
const CAP: f32 = 12.0;

/// What screen readers hear of the scrubber: the time, or that it loads.
pub fn spoken_time(now: f32, length: f32) -> String {
    if length > 0.0 {
        copy::PLAYER_TIME
            .replace("{current}", &timecode(now))
            .replace("{total}", &timecode(length))
    } else {
        copy::PLAYER_LOADING.to_string()
    }
}

/// Paused at first; play toggles, Play after the end starts over; dragging, keys or an assistive step on the scrubber seek once it settles; a file that fails logs and shows the error in place of the transport.
#[component]
pub fn AudioPlayer(props: AudioPlayerProps, cx: Scope<AudioPlayerEvent>) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let (paused, ended, failed, muted) =
        (signal(true), signal(false), signal(false), signal(false));
    let (now, length) = (signal(0.0_f32), signal(0.0_f32));
    let player = element_ref();
    effect(move || {
        let _ = props.src.get();
        failed.set(false);
        ended.set(false);
        paused.set(true);
        now.set(0.0);
        length.set(0.0);
    });
    let travel = signal(1.0_f32);
    let range = move || ValueRange::new(0.0, f64::from(length.get()), 0.0);
    let span = move || travel.get().max(1.0);
    let model = DragModel::new(Axis::Horizontal, untracked(range), untracked(span), 0.0)
        .eased_over(QUICK_MS);
    let media = nsh_core::prelude::video(move || props.src.get().to_string())
        .paused(paused)
        .muted(muted)
        .element_ref(&player)
        .progress_interval(PROGRESS_MS)
        .accessibility_elements_hidden(true)
        .on_load(move |info: &VideoInfo| length.set(info.duration))
        .on_progress(move |p: &VideoProgress| {
            now.set(p.current_time);
            length.set(p.duration);
        })
        .on_end(move || {
            now.set(length.get_untracked());
            paused.set(true);
            ended.set(true);
            cx.emit(AudioPlayerEvent::End);
        })
        .on_error(move |message: &str| {
            log::error!(target: "ely_nsh::player", "{:?} failed to play: {message}", props.title.get_untracked());
            failed.set(true);
        });
    let play = move || {
        if ended.get_untracked() {
            ended.set(false);
            player.seek(0.0);
            now.set(0.0);
            paused.set(false);
        } else {
            paused.set(!paused.get_untracked());
        }
    };
    let play_button = move |size: Size| {
        icon_button()
            .glyph(move || {
                if paused.get() {
                    Glyph::Play
                } else {
                    Glyph::Pause
                }
            })
            .variant(IconButtonVariant::Outline)
            .size(size)
            .disabled(failed)
            .on_press(play)
    };
    let next = move || {
        icon_button()
            .glyph(Glyph::SkipForward)
            .size(Size::Small)
            .disabled(failed)
            .on_press(move || cx.emit(AudioPlayerEvent::Next))
    };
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
    let error = move || {
        when(failed, || {
            text(copy::PLAYER_ERROR)
                .text_size(px(14.0))
                .text_color(move || theme().foreground)
        })
    };
    if variant == AudioPlayerVariant::Mini {
        let played = animated_value(0.0);
        effect(move || {
            let (n, l) = (now.get(), length.get());
            let share = if l > 0.0 {
                (n / l).clamp(0.0, 1.0)
            } else {
                0.0
            };
            nsh_core::prelude::untracked(|| {
                crate::headless::motion::animate(
                    played,
                    share,
                    QUICK_MS,
                    crate::headless::motion::ease_out(),
                )
            });
        });
        return view()
            .relative()
            .flex_row()
            .items_center()
            .gap(SPACE_SMALL)
            .w_full()
            .p(SPACE_SMALL)
            .role(AccessibilityRole::Group)
            .label(props.title)
            .child(media.absolute().w(px(1.0)).h(px(1.0)))
            .child(play_button(Size::Small))
            .child(
                view()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(
                        body(props.title)
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate(),
                    )
                    .child(error()),
            )
            .child(time)
            .child(next())
            .child(
                view()
                    .absolute()
                    .left(px(0.0))
                    .right(px(0.0))
                    .bottom(px(0.0))
                    .h(LINE)
                    .bg(move || theme().primary)
                    .origin_left()
                    .bind_transform(TransformKind::ScaleX, &played),
            )
            .into_element();
    }
    let fill = dynamic(move || {
        let (r, t) = (range(), span());
        view()
            .absolute()
            .inset_0()
            .bg(move || theme().primary)
            .origin_left()
            .bind_transform(TransformKind::ScaleX, &model.fraction(r, t))
    });
    let cap = dynamic(move || {
        let t = span();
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
                &model.drag.interpolate(&[0.0, t], &[0.0, t]),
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
    let scrubber = model
        .bind(
            view()
                .relative()
                .w_full()
                .h(if is_desktop() { px(24.0) } else { TOUCH_TARGET })
                .justify_center()
                .rounded(px(4.0))
                .focus(focus_ring)
                .on_layout(move |b: &Bounds<Points>| travel.set(b.size.width.0))
                .child(
                    view()
                        .relative()
                        .w_full()
                        .h(px(4.0))
                        .rounded(px(2.0))
                        .border(LINE)
                        .border_color(move || theme().border)
                        .bg(move || theme().background)
                        .overflow_hidden()
                        .child(fill),
                )
                .child(view().absolute().inset_0().justify_center().child(cap)),
            range,
            span,
            copy::PLAYER_SEEK,
            move || f64::from(now.get()),
            move || failed.get() || length.get() <= 0.0,
            move |to| {
                player.seek(to);
                now.set(to as f32);
                ended.set(false);
            },
        )
        .accessibility_value(move || {
            let r = range();
            Some(AccessibilityValue {
                min: Some(r.min() as f32),
                max: Some(r.max() as f32),
                now: Some(model.current.get() as f32),
                text: Some(spoken_time(now.get(), length.get()).into()),
            })
        });
    let size = props.size.get_untracked();
    let picture = (variant == AudioPlayerVariant::Video).then(|| {
        view()
            .relative()
            .w_full()
            .overflow_hidden()
            .rounded(RADIUS)
            .bg(move || theme().muted)
            .aspect_ratio(16.0 / 9.0)
            .child(media.clone().absolute().inset_0())
    });
    let hidden_media = picture
        .is_none()
        .then(|| media.absolute().w(px(1.0)).h(px(1.0)));
    view()
        .flex_col()
        .gap(SPACE)
        .w_full()
        .label(props.title)
        .role(AccessibilityRole::Group)
        .children(hidden_media)
        .children(picture)
        .child(
            view()
                .flex_col()
                .gap(px(4.0))
                .child(title(props.title).text_size(match size {
                    Size::Small => px(16.0),
                    Size::Default => px(20.0),
                    Size::Large => px(28.0),
                }))
                .child(body(props.artist)),
        )
        .child(
            view()
                .flex_col()
                .gap(SPACE_SMALL)
                .child(scrubber)
                .child(time),
        )
        .child(error())
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(SPACE)
                .child(
                    icon_button()
                        .glyph(Glyph::SkipBack)
                        .size(Size::Small)
                        .disabled(failed)
                        .on_press(move || cx.emit(AudioPlayerEvent::Previous)),
                )
                .child(play_button(size))
                .child(next())
                .child(
                    icon_button()
                        .glyph(move || {
                            if muted.get() {
                                Glyph::SpeakerOff
                            } else {
                                Glyph::Speaker
                            }
                        })
                        .size(Size::Small)
                        .disabled(failed)
                        .on_press(move || muted.set(!muted.get_untracked())),
                ),
        )
        .into_element()
}

alias!(
    AudioPlayer,
    AudioPlayerVariant::Video,
    #[doc = "The picture at 16:9 above a scrubber and transport."]
    VideoPlayer
);
alias!(
    AudioPlayer,
    AudioPlayerVariant::Mini,
    #[doc = "One row: play, the title, the time and next."]
    MiniPlayer
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scrubber_speaks_the_time_or_that_it_loads() {
        assert_eq!(spoken_time(0.0, 0.0), copy::PLAYER_LOADING);
        let said = spoken_time(65.0, 200.0);
        assert!(said.contains("1:05") && said.contains("3:20"), "{said}");
    }
}
