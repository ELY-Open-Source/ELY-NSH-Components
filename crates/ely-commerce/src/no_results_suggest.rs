//! 0621 NoResultsSuggest: a search that found nothing: the empty plate saying so, a spelling it may have meant, and popular departments to try. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, EmptyStateVariant, Size, StackVariant, TextVariant, button, empty_state, link, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NoResultsSuggest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NoResultsSuggestProps {
    /// What was searched.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// A spelling it may have meant; empty hides it.
    #[prop(default)]
    pub spelling: Prop<SharedString>,
    /// Departments to try.
    #[prop(default)]
    pub popular: Prop<Vec<SharedString>>,
    /// A plate or inline note.
    #[prop(default)]
    pub variant: Prop<NoResultsSuggestVariant>,
}

/// The looks of [`NoResultsSuggest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NoResultsSuggestVariant {
    /// An empty plate.
    #[default]
    Plate,
    /// An inline note.
    Inline,
}

/// What a [`NoResultsSuggest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NoResultsSuggestEvent {
    /// The suggested spelling was searched.
    Spelling,
    /// A department was opened.
    #[args(index)]
    Popular(u32),
}

/// a search that found nothing: the empty plate saying so, a spelling it may have meant, and popular departments to try.
#[component]
pub fn NoResultsSuggest(props: NoResultsSuggestProps, cx: Scope<NoResultsSuggestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let meant = dynamic(move || if props.spelling.with(|s| s.is_empty()) { stack().into_element() } else {
                stack().variant(StackVariant::Row)
                    .child(text().text(copy::NR_MEANT()).variant(TextVariant::Muted))
                    .child(link().text(props.spelling.get()).on_press(move || cx.emit(NoResultsSuggestEvent::Spelling)))
                    .into_element()
            });
            let popular = dynamic(move || stack().variant(StackVariant::Row).children(props.popular.get().into_iter().enumerate().map(|(i, name)|
                button().label(name).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(NoResultsSuggestEvent::Popular(i as u32))))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    empty_state().body(copy::NR_BODY()).title(Prop::bind(move || SharedString::from(copy::NR_TITLE().replace("{query}", &props.query.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { NoResultsSuggestVariant::Plate => EmptyStateVariant::Plate, NoResultsSuggestVariant::Inline => EmptyStateVariant::Inline }))
                )
                .child(
                    meant
                )
                .child(
                    text().text(copy::NR_POPULAR()).variant(TextVariant::Muted)
                )
                .child(
                    popular
                )
        })
    })
}
