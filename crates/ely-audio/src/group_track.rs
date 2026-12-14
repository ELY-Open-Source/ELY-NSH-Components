//! 1289 GroupTrack: a group of tracks under one head: the group name with mute and fold keys, then a fader per member track while unfolded. (compose 39f40aa2)

use ely_nsh_base::{FaderBankEvent, FaderBankVariant, HeadingVariant, Size, StackVariant, TextVariant, ToggleButtonVariant, fader_bank, heading, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GroupTrack`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GroupTrackProps {
    /// The group name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The member tracks.
    #[prop(default)]
    pub members: Prop<Vec<SharedString>>,
    /// Each member's level, 0 to 1.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// The members show.
    #[prop(default)]
    pub expanded: Prop<bool>,
    /// Strips or flush faders.
    #[prop(default)]
    pub variant: Prop<GroupTrackVariant>,
}

/// The looks of [`GroupTrack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupTrackVariant {
    /// Separate strips.
    #[default]
    Strips,
    /// Flush faders.
    Flush,
}

/// What a [`GroupTrack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GroupTrackEvent {
    /// The group was folded or unfolded.
    #[args(folded)]
    Fold(bool),
    /// The group was muted.
    #[args(on)]
    Mute(bool),
    /// A member's fader moved.
    #[args(member, level)]
    Level(u32, f32),
}

/// a group of tracks under one head: the group name with mute and fold keys, then a fader per member track while unfolded.
#[component]
pub fn GroupTrack(props: GroupTrackProps, cx: Scope<GroupTrackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shut = signal(!props.expanded.get_untracked());
            let faders = dynamic(move || if shut.get() { text().variant(TextVariant::Muted).text(SharedString::from(copy::GT_HIDDEN().replace("{n}", &props.members.with(|m| m.len()).to_string()))).into_element() } else {
                fader_bank().label(props.name.get()).channels(props.members.get()).values(props.levels.get()).labels(split(copy::GT_WORDS())).size(Size::Small)
                    .variant(match props.variant.get() { GroupTrackVariant::Strips => FaderBankVariant::Strips, GroupTrackVariant::Flush => FaderBankVariant::Flush })
                    .on_change(move |e: &FaderBankEvent| { let FaderBankEvent::Change(i, v) = e; cx.emit(GroupTrackEvent::Level(*i, *v)) }).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::GT_FOLD()).into_iter().nth(shut.get() as usize).unwrap_or_default()))).pressed(Prop::bind(move || shut.get())).variant(ToggleButtonVariant::Ink).size(Size::Small)
                                .on_change(move |v: &bool| { shut.set(*v); cx.emit(GroupTrackEvent::Fold(*v)) })
                        )
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            toggle_button().label(copy::GT_MUTE()).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(GroupTrackEvent::Mute(*v)))
                        )
                )
                .child(
                    faders
                )
        })
    })
}
