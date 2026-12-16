//! 0929 CaregiverShare: sharing health data with caregivers: who has access and their role, one picked and its access revoked after a confirm, what to share ticked, and a new caregiver invited by email. (compose 7c58d73b)

use ely_nsh_base::{AvatarGroupVariant, ButtonVariant, CheckboxGroupVariant, InlineConfirmVariant, Size, StackVariant, TextFieldVariant, avatar_group, button, checkbox_group, inline_confirm, list, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CaregiverShare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CaregiverShareProps {
    /// The people with access.
    #[prop(default)]
    pub caregivers: Prop<Vec<SharedString>>,
    /// Each one's role.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// Share rows or cards.
    #[prop(default)]
    pub variant: Prop<CaregiverShareVariant>,
}

/// The looks of [`CaregiverShare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CaregiverShareVariant {
    /// Share rows.
    #[default]
    List,
    /// Share cards.
    Card,
}

/// What a [`CaregiverShare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CaregiverShareEvent {
    /// An invite was sent.
    #[args(email, items)]
    Invite(String, Vec<String>),
    /// Access was revoked.
    #[args(caregiver)]
    Revoke(u32),
}

/// sharing health data with caregivers: who has access and their role, one picked and its access revoked after a confirm, what to share ticked, and a new caregiver invited by email.
#[component]
pub fn CaregiverShare(props: CaregiverShareProps, cx: Scope<CaregiverShareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let email = signal(String::new());
            let items = signal(Vec::<String>::new());
            stack().variant(StackVariant::Column)
                .child(
                    avatar_group().label(copy::CG_PEOPLE()).names(props.caregivers).max(4).overflow(copy::CG_MORE()).more(copy::CG_MORE_SPOKEN()).variant(AvatarGroupVariant::Row)
                )
                .child(
                    list().label(copy::CG_ACCESS()).items(props.caregivers).descriptions(props.roles).empty(copy::CG_NONE()).on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    inline_confirm().action(copy::CG_REVOKE()).prompt(copy::CG_PROMPT()).confirm(copy::CG_CONFIRM()).cancel(copy::CG_CANCEL()).done(copy::CG_DONE()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                        .on_confirm(move || cx.emit(CaregiverShareEvent::Revoke(at.get())))
                )
                .child(
                    checkbox_group().label(copy::CG_SHARE()).items(split(copy::CG_ITEMS())).on_change(move |v: &Vec<String>| items.set(v.clone()))
                        .variant(Prop::bind(move || match props.variant.get() { CaregiverShareVariant::List => CheckboxGroupVariant::List, CaregiverShareVariant::Card => CheckboxGroupVariant::Card }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::CG_EMAIL()).placeholder(copy::CG_EMAIL_HINT()).variant(TextFieldVariant::Email).on_change(move |v: &String| email.set(v.clone()))
                        )
                        .child(
                            button().label(copy::CG_INVITE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || email.with(|e| !e.contains('@')))).on_press(move || cx.emit(CaregiverShareEvent::Invite(email.get(), items.get())))
                        )
                )
        })
    })
}
