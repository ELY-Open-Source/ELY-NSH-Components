//! 2521 PublicNotice: public notices open for comment: the notices, the chosen notice's text, the time left to comment, and a box to send an objection. (compose 13cd6e1b)

use ely_nsh_base::{ButtonVariant, CardVariant, CountdownVariant, Size, StackVariant, button, card, countdown, list, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PublicNotice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PublicNoticeProps {
    /// The notices.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each notice's text.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// When each notice was posted.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Each notice's comment deadline, ms since the epoch.
    #[prop(default)]
    pub deadlines: Prop<Vec<f64>>,
    /// Segments or inline.
    #[prop(default)]
    pub variant: Prop<PublicNoticeVariant>,
}

/// The looks of [`PublicNotice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PublicNoticeVariant {
    /// Segments.
    #[default]
    Segments,
    /// Inline.
    Inline,
}

/// What a [`PublicNotice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PublicNoticeEvent {
    /// An objection was sent.
    #[args(notice, text)]
    Object(u32, String),
}

/// public notices open for comment: the notices, the chosen notice's text, the time left to comment, and a box to send an objection.
#[component]
pub fn PublicNotice(props: PublicNoticeProps, cx: Scope<PublicNoticeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0usize);
            let text = signal(SharedString::default());
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::PN_NOTICES()).items(props.titles).descriptions(props.dates).empty(copy::PN_NONE()).size(Size::Small).on_select(move |i: &u32| at.set(*i as usize))
                )
                .child(
                    card().title(Prop::bind(move || props.titles.with(|t| cell(t, at.get())))).body(Prop::bind(move || props.bodies.with(|b| cell(b, at.get())))).variant(CardVariant::Rail)
                        .child(
                            countdown().label(copy::PN_LEFT()).target(Prop::bind(move || props.deadlines.with(|d| d.get(at.get()).copied().unwrap_or(0.0)))).units(split(copy::PN_UNITS())).done(copy::PN_CLOSED())
                                .variant(Prop::bind(move || match props.variant.get() { PublicNoticeVariant::Segments => CountdownVariant::Segments, PublicNoticeVariant::Inline => CountdownVariant::Inline }))
                        )
                )
                .child(
                    text_area().label(copy::PN_OBJECT()).value(Prop::bind(move || text.get())).placeholder(copy::PN_OBJECT_HINT()).max(800).on_change(move |v: &String| text.set(SharedString::from(v.clone())))
                )
                .child(
                    button().label(copy::PN_SEND()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || text.get().trim().is_empty()))
                        .on_press(move || cx.emit(PublicNoticeEvent::Object(at.get() as u32, text.get().to_string())))
                )
        })
    })
}
