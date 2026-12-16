//! 0941 FlashcardDeck: studying a deck card by card: the prompt on the card, a key that turns it to the answer, grade keys once it is turned, and dots for where the learner is in the deck. (compose 06b0671c)

use ely_nsh_base::{CardVariant, PageDotsVariant, Size, StackVariant, button_group, card, page_dots, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FlashcardDeck`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlashcardDeckProps {
    /// Each card's prompt.
    #[prop(default)]
    pub fronts: Prop<Vec<SharedString>>,
    /// Each card's answer.
    #[prop(default)]
    pub backs: Prop<Vec<SharedString>>,
    /// Outline or ink cards.
    #[prop(default)]
    pub variant: Prop<FlashcardDeckVariant>,
}

/// The looks of [`FlashcardDeck`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlashcardDeckVariant {
    /// Outlined cards.
    #[default]
    Outline,
    /// Ink cards.
    Ink,
}

/// What a [`FlashcardDeck`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlashcardDeckEvent {
    /// The turned card was graded: again, hard, good or easy.
    #[args(grade)]
    Grade(u32),
}

/// studying a deck card by card: the prompt on the card, a key that turns it to the answer, grade keys once it is turned, and dots for where the learner is in the deck.
#[component]
pub fn FlashcardDeck(props: FlashcardDeckProps, cx: Scope<FlashcardDeckEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let turned = signal(false);
            let total = move || props.fronts.with(|f| f.len() as u32);
            let face = move || { let i = at.get() as usize; if turned.get() { props.backs.with(|b| b.get(i).cloned().unwrap_or_default()) } else { props.fronts.with(|f| f.get(i).cloned().unwrap_or_default()) } };
            let place = move || SharedString::from(copy::FD_PLACE().replace("{n}", &(at.get() + 1).to_string()).replace("{total}", &total().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    card().title(Prop::bind(move || SharedString::from(if turned.get() { copy::FD_ANSWER() } else { copy::FD_PROMPT() }))).body(Prop::bind(face)).meta(Prop::bind(place))
                        .action(Prop::bind(move || SharedString::from(if turned.get() { SharedString::default() } else { copy::FD_TURN() })))
                        .variant(Prop::bind(move || match props.variant.get() { FlashcardDeckVariant::Outline => CardVariant::Outline, FlashcardDeckVariant::Ink => CardVariant::Ink }))
                        .on_action(move || turned.set(true))
                )
                .child(
                    button_group().label(copy::FD_GRADES_LABEL()).items(split(copy::FD_GRADES())).size(Size::Small).disabled(Prop::bind(move || !turned.get()))
                        .on_press(move |g: &u32| { cx.emit(FlashcardDeckEvent::Grade(*g)); turned.set(false); if at.get() + 1 < total() { at.set(at.get() + 1) } })
                )
                .child(
                    page_dots().total(Prop::bind(total)).value(Prop::bind(move || at.get())).label(copy::FD_DOTS()).item_label(copy::FD_DOT()).variant(PageDotsVariant::Bars).on_change(move |i: &u32| { at.set(*i); turned.set(false) })
                )
        })
    })
}
