//! 2538 FeedbackThumbs: rating a reply: a good and a bad key, and after bad, the reasons to tick, a note and a key to send it. (compose 56501100)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, TextVariant, ToggleButtonVariant, button, chip_select, stack, text, text_area, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FeedbackThumbs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FeedbackThumbsProps {
    /// Ink or accent.
    #[prop(default)]
    pub variant: Prop<FeedbackThumbsVariant>,
}

/// The looks of [`FeedbackThumbs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeedbackThumbsVariant {
    /// Ink.
    #[default]
    Ink,
    /// Accent.
    Accent,
}

/// What a [`FeedbackThumbs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeedbackThumbsEvent {
    /// A rating was set: 0 none, 1 good, 2 bad.
    #[args(rating)]
    Rate(u32),
    /// The reasons and note were sent.
    #[args(reasons, note)]
    Report(Vec<String>, String),
}

/// rating a reply: a good and a bad key, and after bad, the reasons to tick, a note and a key to send it.
#[component]
pub fn FeedbackThumbs(props: FeedbackThumbsProps, cx: Scope<FeedbackThumbsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rate = signal(0u32);
            let note = signal(String::new());
            let picked = signal(Vec::<String>::new());
            let look = move || match props.variant.get() { FeedbackThumbsVariant::Ink => ToggleButtonVariant::Ink, FeedbackThumbsVariant::Accent => ToggleButtonVariant::Accent };
            let set = move |v: u32, on: bool| { let r = if on { v } else { 0 }; rate.set(r); cx.emit(FeedbackThumbsEvent::Rate(r)) };
            let detail = dynamic(move || if rate.get() == 2 { stack().variant(StackVariant::Column)
              .child(chip_select().label(copy::FT_WHY()).items(split(copy::FT_REASONS())).size(Size::Small)
                .value(Prop::bind(move || picked.with(|p| p.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| picked.set(v.clone())))
              .child(text_area().label(copy::FT_NOTE()).placeholder(copy::FT_HINT()).max(500u32).value(Prop::bind(move || SharedString::from(note.get()))).on_change(move |v: &String| note.set(v.clone())))
              .child(button().label(copy::FT_SEND()).variant(ButtonVariant::Primary).size(Size::Small)
                .on_press(move || cx.emit(FeedbackThumbsEvent::Report(picked.get_untracked(), note.get_untracked())))).into_element()
              } else { text().variant(TextVariant::Muted).text(if rate.get() == 1 { copy::FT_THANKS() } else { copy::FT_ASK() }).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::FT_GOOD()).pressed(Prop::bind(move || rate.get() == 1)).variant(Prop::bind(look)).size(Size::Small).on_change(move |on: &bool| set(1, *on))
                        )
                        .child(
                            toggle_button().label(copy::FT_BAD()).pressed(Prop::bind(move || rate.get() == 2)).variant(Prop::bind(look)).size(Size::Small).on_change(move |on: &bool| set(2, *on))
                        )
                )
                .child(
                    detail
                )
        })
    })
}
