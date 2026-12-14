//! 1902 GroupSettings: a group's settings: its name, who can find and join it, what members may do, and a delete key held down to confirm. (compose 514165b9)

use ely_nsh_base::{CalloutVariant, CheckboxGroupVariant, HoldButtonVariant, RadioGroupVariant, StackVariant, callout, checkbox_group, hold_button, radio_group, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GroupSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GroupSettingsProps {
    /// The group's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// 0 public, 1 private, 2 hidden.
    #[prop(default)]
    pub privacy: Prop<u32>,
    /// The member permissions that are on.
    #[prop(default)]
    pub rules: Prop<Vec<SharedString>>,
    /// Choices as a list or as cards.
    #[prop(default)]
    pub variant: Prop<GroupSettingsVariant>,
}

/// The looks of [`GroupSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupSettingsVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`GroupSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GroupSettingsEvent {
    /// The name was changed.
    #[args(name)]
    Rename(String),
    /// The privacy changed.
    #[args(privacy)]
    Privacy(u32),
    /// The member permissions changed.
    #[args(rules)]
    Rules(Vec<String>),
    /// The group was deleted.
    Delete,
}

/// a group's settings: its name, who can find and join it, what members may do, and a delete key held down to confirm.
#[component]
pub fn GroupSettings(props: GroupSettingsProps, cx: Scope<GroupSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look_r = move || match props.variant.get() { GroupSettingsVariant::List => RadioGroupVariant::List, GroupSettingsVariant::Card => RadioGroupVariant::Card };
            let look_c = move || match props.variant.get() { GroupSettingsVariant::List => CheckboxGroupVariant::List, GroupSettingsVariant::Card => CheckboxGroupVariant::Card };
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::GS_NAME()).value(props.name).on_submit(move |v: &String| cx.emit(GroupSettingsEvent::Rename(v.clone())))
                )
                .child(
                    radio_group().label(copy::GS_PRIVACY()).items(split(copy::GS_PRIVACIES())).hints(split(copy::GS_PRIVACY_HINTS())).value(props.privacy).variant(Prop::bind(look_r))
                        .on_change(move |i: &u32| cx.emit(GroupSettingsEvent::Privacy(*i)))
                )
                .child(
                    checkbox_group().label(copy::GS_RULES()).items(split(copy::GS_RULE_ITEMS())).value(Prop::bind(move || props.rules.get())).variant(Prop::bind(look_c))
                        .on_change(move |v: &Vec<String>| cx.emit(GroupSettingsEvent::Rules(v.clone())))
                )
                .child(
                    callout().title(copy::GS_DANGER()).body(copy::GS_DANGER_BODY()).variant(CalloutVariant::Warning)
                )
                .child(
                    hold_button().label(copy::GS_DELETE()).variant(HoldButtonVariant::Erase).on_confirm(move || cx.emit(GroupSettingsEvent::Delete))
                )
        })
    })
}
