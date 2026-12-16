//! 1023 ClubDirectory: clubs to join: a switch between club kinds, the clubs of that kind with when they meet, and the one chosen with its members, a line about it and a key to join or leave. (compose 06b0671c)

use ely_nsh_base::{AvatarGroupVariant, ListVariant, Size, StackVariant, TextVariant, ToggleButtonVariant, avatar_group, list, segmented_control, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClubDirectory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClubDirectoryProps {
    /// The clubs.
    #[prop(default)]
    pub clubs: Prop<Vec<SharedString>>,
    /// Each club's kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// When each meets.
    #[prop(default)]
    pub meets: Prop<Vec<SharedString>>,
    /// A line about each.
    #[prop(default)]
    pub blurbs: Prop<Vec<SharedString>>,
    /// Each club's members.
    #[prop(default)]
    pub members: Prop<Vec<Vec<SharedString>>>,
    /// The clubs the student is in.
    #[prop(default)]
    pub joined: Prop<Vec<u32>>,
    /// Rows or numbered.
    #[prop(default)]
    pub variant: Prop<ClubDirectoryVariant>,
}

/// The looks of [`ClubDirectory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClubDirectoryVariant {
    /// Rows.
    #[default]
    Rows,
    /// Numbered.
    Index,
}

/// What a [`ClubDirectory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClubDirectoryEvent {
    /// A club was joined or left.
    #[args(club, joined)]
    Join(u32, bool),
}

/// clubs to join: a switch between club kinds, the clubs of that kind with when they meet, and the one chosen with its members, a line about it and a key to join or leave.
#[component]
pub fn ClubDirectory(props: ClubDirectoryProps, cx: Scope<ClubDirectoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let at = signal(None::<usize>);
            let mine = signal(Vec::<u32>::new());
            effect(move || mine.set(props.joined.get()));
            let kinds = move || { let mut k: Vec<SharedString> = Vec::new(); for x in props.kinds.get() { if !k.contains(&x) { k.push(x) } } k };
            let keep = move || props.kinds.with(|k| { let want = kinds().get(kind.get() as usize).cloned(); (0..k.len()).filter(|i| Some(&k[*i]) == want.as_ref()).collect::<Vec<_>>() });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CD_KIND()).items(Prop::bind(kinds)).value(Prop::bind(move || kind.get())).size(Size::Small).on_change(move |i: &u32| { kind.set(*i); at.set(None) })
                )
                .child(
                    list().label(copy::CD_LABEL()).empty(copy::CD_EMPTY())
                        .items(Prop::bind(move || { let k = keep(); props.clubs.with(|c| k.iter().map(|i| c[*i].clone()).collect::<Vec<_>>()) }))
                        .descriptions(Prop::bind(move || { let k = keep(); props.meets.with(|m| k.iter().filter_map(|i| m.get(*i).cloned()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { ClubDirectoryVariant::Rows => ListVariant::Rows, ClubDirectoryVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| at.set(keep().get(*i as usize).copied()))
                )
                .child(
                    text().text(Prop::bind(move || at.get().and_then(|i| props.blurbs.with(|b| b.get(i).cloned())).unwrap_or_else(|| SharedString::from(copy::CD_PICK())))).variant(TextVariant::Card)
                )
                .child(
                    avatar_group().names(Prop::bind(move || at.get().and_then(|i| props.members.with(|m| m.get(i).cloned())).unwrap_or_default())).label(copy::CD_MEMBERS()).max(5).overflow(copy::CD_OVERFLOW()).more(copy::CD_MORE()).variant(AvatarGroupVariant::Row).size(Size::Small)
                )
                .child(
                    toggle_button().label(copy::CD_JOIN()).pressed(Prop::bind(move || at.get().is_some_and(|i| mine.with(|m| m.contains(&(i as u32)))))).disabled(Prop::bind(move || at.get().is_none())).variant(ToggleButtonVariant::Accent).size(Size::Small)
                        .on_change(move |v: &bool| { if let Some(i) = at.get() { let i = i as u32; mine.update(|m| { m.retain(|x| *x != i); if *v { m.push(i) } }); cx.emit(ClubDirectoryEvent::Join(i, *v)) } })
                )
        })
    })
}
