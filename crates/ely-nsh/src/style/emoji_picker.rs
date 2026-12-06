//! EmojiPicker: Unicode's emoji by CLDR group, or by a name search, in a grid of square cells.

use emojis::Group;
use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    form_field::named,
    scroll_area::scroll_area,
    text_field::{TextFieldVariant, text_field},
    tokens::{LINE, RADIUS, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::{copy, headless::motion::QUICK_MS};

/// The props of [`EmojiPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmojiPickerProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The chosen emoji, empty for none; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of an [`EmojiPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmojiPickerEvent {
    /// An emoji was chosen.
    Change(SharedString),
}

/// Search results shown at once.
const FOUND: usize = 64;

/// The groups in CLDR order, each with its writer name.
const GROUPS: [(Group, &str); 9] = [
    (Group::SmileysAndEmotion, copy::EMOJI_SMILEYS),
    (Group::PeopleAndBody, copy::EMOJI_PEOPLE),
    (Group::AnimalsAndNature, copy::EMOJI_NATURE),
    (Group::FoodAndDrink, copy::EMOJI_FOOD),
    (Group::TravelAndPlaces, copy::EMOJI_TRAVEL),
    (Group::Activities, copy::EMOJI_ACTIVITIES),
    (Group::Objects, copy::EMOJI_OBJECTS),
    (Group::Symbols, copy::EMOJI_SYMBOLS),
    (Group::Flags, copy::EMOJI_FLAGS),
];

/// The emoji shown: the group's, or up to [`FOUND`] whose CLDR name holds the query.
pub(crate) fn shown(group: usize, query: &str) -> Vec<(&'static str, &'static str)> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return GROUPS[group]
            .0
            .emojis()
            .map(|e| (e.as_str(), e.name()))
            .collect();
    }
    emojis::iter()
        .filter(|e| e.name().contains(&q))
        .take(FOUND)
        .map(|e| (e.as_str(), e.name()))
        .collect()
}

/// The cell's side and glyph size per step.
fn cell(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (32.0, 18.0),
        Size::Default => (40.0, 22.0),
        Size::Large => (48.0, 28.0),
    }
}

/// Search first, then the groups, then the grid; arrows move in the grid (NSH's radio group).
#[component]
pub fn EmojiPicker(props: EmojiPickerProps, cx: Scope<EmojiPickerEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let group = signal(0usize);
    let query = signal(SharedString::default());
    let list = computed(move || shown(group.get(), &query.get()));
    let tab = move |(index, (g, name)): (usize, &(Group, &'static str))| {
        let on = move || group.get() == index && query.get().is_empty();
        let face = g.emojis().next().map_or("", |e| e.as_str());
        let name = *name;
        touch_target(
            nsh_base::toggle()
                .pressed(on)
                .disabled(props.disabled)
                .accessibility_label(name)
                .on_change(move |_: &bool| {
                    group.set(index);
                    query.set(SharedString::default());
                })
                .size(px(32.0))
                .items_center()
                .justify_center()
                .rounded(RADIUS)
                .border_b(LINE)
                .border_color(move || {
                    if on() {
                        theme().foreground
                    } else {
                        theme().background
                    }
                })
                .transition_colors()
                .duration(QUICK_MS)
                .hover(|s| s.bg(move || theme().muted))
                .focus(focus_ring)
                .child(text(face).text_size(px(16.0))),
        )
    };
    let tabs = nsh_base::toolbar()
        .flex_row()
        .flex_wrap()
        .gap(px(4.0))
        .accessibility_label(move || Some(format!("{}, {}", spoken(), copy::EMOJI_GROUPS).into()))
        .children(GROUPS.iter().enumerate().map(tab).collect::<Vec<_>>());
    let item = move |emoji: ReadSignal<(&'static str, &'static str)>, _: ReadSignal<usize>| {
        let chosen = move || props.value.get().as_ref() == emoji.get().0;
        let face = nsh_base::radio()
            .checked(chosen)
            .disabled(props.disabled)
            .accessibility_label(move || Some(SharedString::from(emoji.get().1)))
            .on_change(move |_: &bool| {
                cx.emit(EmojiPickerEvent::Change(emoji.get_untracked().0.into()))
            })
            .size(move || px(cell(props.size.get()).0))
            .items_center()
            .justify_center()
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || {
                if chosen() {
                    theme().foreground
                } else {
                    theme().background
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .child(
                text(move || SharedString::from(emoji.get().0))
                    .text_size(move || px(cell(props.size.get()).1)),
            );
        touch_target(face)
    };
    let grid = nsh_base::radio_group().flex_row().flex_wrap().child(each(
        move || list.get(),
        |e| e.0,
        item,
    ));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w(move || px(cell(props.size.get()).0 * 8.0))
        .role(AccessibilityRole::Group)
        .label(spoken)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(label(props.label))
        .child(
            text_field()
                .label(SharedString::from(copy::EMOJI_SEARCH))
                .value(move || query.get())
                .variant(TextFieldVariant::Search)
                .size(props.size)
                .disabled(props.disabled)
                .on_change(move |q: &SharedString| query.set(q.clone())),
        )
        .child(tabs)
        .child(
            view().h(move || px(cell(props.size.get()).0 * 6.0)).child(
                scroll_area()
                    .label(move || {
                        SharedString::from(format!("{}, {}", spoken(), copy::EMOJI_GRID))
                    })
                    .child(grid),
            ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_and_search_find_emoji() {
        assert!(shown(0, "").iter().any(|e| e.0 == "😀"));
        assert!(shown(8, "").len() > 100);
        let found = shown(0, "rocket");
        assert!(found.iter().any(|e| e.0 == "🚀"));
        assert!(shown(0, "e").len() <= FOUND);
    }
}
