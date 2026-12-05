//! AvatarGroup: the first few people of a list as overlapping avatars, the rest as a count.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    avatar::{avatar, classes},
    tokens::{FONT_MONO, LINE, Size},
};

/// The props of [`AvatarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarGroupProps {
    /// What screen readers call the group.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The people, in order.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// At most this many avatars show, 1 at least.
    #[prop(default = 4)]
    pub limit: Prop<u32>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What screen readers hear: the group's name, then everyone in it, shown or folded into the count.
fn spoken(label: &str, names: &[SharedString]) -> SharedString {
    let people = names
        .iter()
        .map(SharedString::as_ref)
        .collect::<Vec<_>>()
        .join(", ");
    match (label.is_empty(), people.is_empty()) {
        (_, true) => SharedString::from(label.to_owned()),
        (true, false) => SharedString::from(people),
        (false, false) => SharedString::from(format!("{label}: {people}")),
    }
}

/// The people shown and the count of the rest.
fn split(people: usize, limit: u32) -> (usize, usize) {
    let shown = people.min(limit.max(1) as usize);
    (shown, people - shown)
}

/// NSH's group says how many people it stands for; each avatar overlaps the one before by a quarter, set off by a ring of the ground.
#[component]
pub fn AvatarGroup(props: AvatarGroupProps) -> impl IntoElement {
    let counts = move || props.names.with(|n| split(n.len(), props.limit.get()));
    let rest = move || counts().1;
    let overlap = move || -match props.size.get() {
        Size::Small => 6.0,
        Size::Default => 8.0,
        Size::Large => 12.0,
    };
    view()
        .flex_row()
        .items_center()
        .self_start()
        .child(
            nsh_base::avatar_group()
                .limit(move || counts().0 as u32)
                .total(move || Some(props.names.with(Vec::len) as u32))
                .accessibility_label(move || Some(spoken(&props.label.get(), &props.names.get())))
                .flex_row()
                .child(dynamic(move || {
                    let shown = counts().0;
                    props
                        .names
                        .get()
                        .into_iter()
                        .take(shown)
                        .enumerate()
                        .map(|(i, name)| {
                            view()
                                .ml(move || px(if i == 0 { 0.0 } else { overlap() }))
                                .rounded(px(5.0))
                                .border(px(2.0))
                                .border_color(move || theme().background)
                                .child(avatar().name(name).size(props.size))
                                .into_element()
                        })
                        .collect::<Vec<_>>()
                })),
        )
        .child(when(
            move || rest() > 0,
            move || {
                view()
                    .ml(px(8.0))
                    .px(px(4.0))
                    .rounded(px(4.0))
                    .border(LINE)
                    .border_color(move || theme().border)
                    .accessibility_elements_hidden(true)
                    .child(
                        text(move || SharedString::from(format!("+{}", rest())))
                            .font_family(FONT_MONO.family)
                            .tabular_nums()
                            .text_size(px(12.0))
                            .text_color(move || theme().muted_foreground),
                    )
                    .app_class(move || {
                        Some(SharedString::from(
                            classes(props.size.get()).split(' ').nth(1).unwrap_or("h-8"),
                        ))
                    })
                    .justify_center()
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_few_show_and_the_rest_count() {
        assert_eq!(split(6, 4), (4, 2));
        assert_eq!(split(3, 4), (3, 0));
        assert_eq!(split(5, 0), (1, 4));
    }
}
