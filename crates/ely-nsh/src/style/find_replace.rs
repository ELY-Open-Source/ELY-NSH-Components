//! FindReplace: a find field with the match count and previous/next, a replace field with Replace and Replace all, and a case toggle; it works on the text the app passes.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    glyph::Glyph,
    icon_button::icon_button,
    text_field::{TextFieldVariant, text_field},
    toggle_button::toggle_button,
    tokens::{FONT_MONO, Size},
};
use crate::{copy, headless::find};

/// The props of [`FindReplace`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FindReplaceProps {
    /// What screen readers call the group.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The text searched; the app owns it and hears `onReplace`.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No finding or replacing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`FindReplace`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FindReplaceEvent {
    /// The current match moved: its start and end, in characters.
    #[args(start, end)]
    Select(u32, u32),
    /// A replacement made new text.
    Replace(SharedString),
}

/// The count text, shown once a query is typed: the current match of all, or none.
fn count(current: Option<usize>, total: usize) -> SharedString {
    match current {
        Some(i) if total > 0 => copy::FIND_COUNT
            .replace("{current}", &(i + 1).to_string())
            .replace("{total}", &total.to_string())
            .into(),
        _ => copy::FIND_NONE.into(),
    }
}

/// Matches are recomputed when the text, the query or the case changes; Return in the find field goes to the next one.
#[component]
pub fn FindReplace(props: FindReplaceProps, cx: Scope<FindReplaceEvent>) -> impl IntoElement {
    let query = signal(SharedString::default());
    let with = signal(SharedString::default());
    let case = signal(false);
    let at = signal(0usize);
    let found = computed(move || {
        props
            .text
            .with(|t| find::matches(t, &query.get(), case.get()))
    });
    let current = move || {
        let n = found.with(Vec::len);
        (n > 0).then(|| at.get().min(n - 1))
    };
    let select = move |i: usize| {
        at.set(i);
        if let Some((s, e)) = found.with_untracked(|f| f.get(i).copied()) {
            cx.emit(FindReplaceEvent::Select(s as u32, e as u32));
        }
    };
    let go = move |back: bool| {
        let n = found.with_untracked(Vec::len);
        if let Some(i) = find::step(at.get_untracked(), n, back) {
            select(i);
        }
    };
    let none = move || props.disabled.get() || found.with(Vec::is_empty);
    let replace = move |all: bool| {
        let ranges = found.with_untracked(Clone::clone);
        let Some(i) = current() else { return };
        let picked = if all { &ranges[..] } else { &ranges[i..=i] };
        let next = find::replace(&props.text.get_untracked(), picked, &with.get_untracked());
        log::info!("replaced {} match(es)", picked.len());
        cx.emit(FindReplaceEvent::Replace(next.into()));
    };
    let size = move || props.size.get();
    let field = |name: &'static str, value: Signal<SharedString>| {
        text_field()
            .label(SharedString::from(name))
            .value(value)
            .variant(TextFieldVariant::Code)
            .size(size)
            .disabled(props.disabled)
    };
    let row = || view().flex_row().items_end().gap(px(8.0)).w_full();
    view()
        .flex_col()
        .gap(px(12.0))
        .w_full()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(
            row()
                .child(
                    view().flex_1().min_w_0().child(
                        field(copy::FIND_LABEL, query)
                            .on_change(move |t: &SharedString| {
                                query.set(t.clone());
                                at.set(0);
                            })
                            .on_submit(move |_: &SharedString| go(false)),
                    ),
                )
                .child(when(
                    move || !query.with(|q| q.is_empty()),
                    move || {
                        text(move || count(current(), found.with(Vec::len)))
                            .font_family(FONT_MONO.family)
                            .tabular_nums()
                            .number_of_lines(1u32)
                            .text_size(px(12.0))
                            .text_color(move || theme().muted_foreground)
                            .pb(px(10.0))
                    },
                ))
                .child(
                    icon_button()
                        .glyph(Glyph::ChevronLeft)
                        .label(SharedString::from(copy::FIND_PREVIOUS))
                        .size(size)
                        .disabled(none)
                        .on_press(move || go(true)),
                )
                .child(
                    icon_button()
                        .glyph(Glyph::ChevronRight)
                        .label(SharedString::from(copy::FIND_NEXT))
                        .size(size)
                        .disabled(none)
                        .on_press(move || go(false)),
                ),
        )
        .child(
            row()
                .child(
                    view().flex_1().min_w_0().child(
                        field(copy::FIND_REPLACE_LABEL, with)
                            .on_change(move |t: &SharedString| with.set(t.clone())),
                    ),
                )
                .child(
                    button()
                        .label(SharedString::from(copy::FIND_REPLACE))
                        .size(size)
                        .disabled(none)
                        .on_press(move || replace(false)),
                )
                .child(
                    button()
                        .variant(ButtonVariant::Ghost)
                        .label(SharedString::from(copy::FIND_REPLACE_ALL))
                        .size(size)
                        .disabled(none)
                        .on_press(move || replace(true)),
                ),
        )
        .child(
            view().flex_row().child(
                toggle_button()
                    .label(SharedString::from(copy::FIND_CASE))
                    .pressed(case)
                    .size(Size::Small)
                    .disabled(props.disabled)
                    .on_change(move |on: &bool| {
                        case.set(*on);
                        at.set(0);
                    }),
            ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_count_reads_one_based_or_none() {
        assert_eq!(count(Some(1), 9), "2/9");
        assert_eq!(count(None, 0), "No matches");
    }
}
