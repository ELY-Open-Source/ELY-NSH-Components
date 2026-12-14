//! 1906 RoleBadges: the roles a member holds as tags, each removable by those allowed, with a key that adds one from the roles not yet held. (compose 514165b9)

use ely_nsh_base::{Size, SplitButtonVariant, StackVariant, TagVariant, label, split_button, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoleBadges`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoleBadgesProps {
    /// The roles held.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// The roles that can be added.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// Outline, ink or rail tags.
    #[prop(default)]
    pub variant: Prop<RoleBadgesVariant>,
    /// The tag height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`RoleBadges`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoleBadgesVariant {
    /// Outline tags.
    #[default]
    Outline,
    /// Ink tags.
    Ink,
    /// Rail tags.
    Rail,
}

/// What a [`RoleBadges`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoleBadgesEvent {
    /// A role was removed.
    #[args(role)]
    Remove(u32),
    /// A role was added, an index in `options`.
    #[args(role)]
    Add(u32),
}

/// the roles a member holds as tags, each removable by those allowed, with a key that adds one from the roles not yet held.
#[component]
pub fn RoleBadges(props: RoleBadgesProps, cx: Scope<RoleBadgesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tags = dynamic(move || stack().variant(StackVariant::Row).children(props.roles.get().into_iter().enumerate().map(move |(i, r)|
              tag().label(r.clone()).remove(SharedString::from(copy::RB_REMOVE().replace("{role}", &r))).size(props.size.get())
                .variant(match props.variant.get() { RoleBadgesVariant::Outline => TagVariant::Outline, RoleBadgesVariant::Ink => TagVariant::Ink, RoleBadgesVariant::Rail => TagVariant::Rail })
                .on_remove(move || cx.emit(RoleBadgesEvent::Remove(i as u32))))).into_element());
            stack().variant(StackVariant::Row)
                .child(
                    label().text(copy::RB_LABEL())
                )
                .child(
                    tags
                )
                .child(
                    split_button().label(copy::RB_ADD()).items(props.options).more(copy::RB_MORE()).variant(SplitButtonVariant::Outline).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(RoleBadgesEvent::Add(*i)))
                )
        })
    })
}
