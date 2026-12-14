//! 0490 RecentPayeesRow: the people paid lately as overlapping avatars over a row of keys by name; a new payee one key further. (compose 4b766c6f)

use ely_nsh_base::{AvatarGroupVariant, ButtonGroupVariant, IconButtonVariant, IconGlyph, Size, StackVariant, avatar_group, button_group, icon_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecentPayeesRow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecentPayeesRowProps {
    /// The recent payees, latest first.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Outlined or primary keys.
    #[prop(default)]
    pub variant: Prop<RecentPayeesRowVariant>,
    /// The avatars' and keys' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`RecentPayeesRow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecentPayeesRowVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Primary keys.
    Primary,
}

/// What a [`RecentPayeesRow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecentPayeesRowEvent {
    /// A payee was chosen.
    #[args(index)]
    Select(u32),
    /// A new payee was asked for.
    Add,
}

/// the people paid lately as overlapping avatars over a row of keys by name; a new payee one key further.
#[component]
pub fn RecentPayeesRow(props: RecentPayeesRowProps, cx: Scope<RecentPayeesRowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    avatar_group().names(props.names).label(copy::RP_LABEL()).max(5).overflow(copy::RP_OVERFLOW()).more(copy::RP_MORE()).variant(AvatarGroupVariant::Stack).size(props.size)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button_group().items(props.names).label(copy::RP_LABEL()).size(props.size)
                                .variant(Prop::bind(move || match props.variant.get() { RecentPayeesRowVariant::Outline => ButtonGroupVariant::Outline, RecentPayeesRowVariant::Primary => ButtonGroupVariant::Primary }))
                                .on_press(move |i: &u32| cx.emit(RecentPayeesRowEvent::Select(*i)))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Plus).label(copy::RP_ADD()).variant(IconButtonVariant::Outline).size(props.size)
                                .on_press(move || cx.emit(RecentPayeesRowEvent::Add))
                        )
                )
        })
    })
}
