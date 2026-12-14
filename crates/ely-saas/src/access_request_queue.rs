//! 1091 AccessRequestQueue: requests for access waiting for an answer: who asked for what and why, the chosen request spelled out, a role to grant, and keys to approve or deny. (compose 3f0af7ff)

use ely_nsh_base::{CalloutVariant, ConversationListVariant, Size, StackVariant, button_group, callout, conversation_list, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccessRequestQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccessRequestQueueProps {
    /// Who asked.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// What each asked for.
    #[prop(default)]
    pub resources: Prop<Vec<SharedString>>,
    /// Why each asked.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// When each asked.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Rows or dense rows.
    #[prop(default)]
    pub variant: Prop<AccessRequestQueueVariant>,
}

/// The looks of [`AccessRequestQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccessRequestQueueVariant {
    /// Rows.
    #[default]
    Rows,
    /// Dense rows.
    Dense,
}

/// What a [`AccessRequestQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccessRequestQueueEvent {
    /// A request was approved with a role.
    #[args(request, role)]
    Approve(u32, u32),
    /// A request was denied.
    #[args(request)]
    Deny(u32),
}

/// requests for access waiting for an answer: who asked for what and why, the chosen request spelled out, a role to grant, and keys to approve or deny.
#[component]
pub fn AccessRequestQueue(props: AccessRequestQueueProps, cx: Scope<AccessRequestQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let role = signal(2u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = move |v: Vec<SharedString>| v.get(at.get() as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Row)
                .child(
                    conversation_list().label(copy::AR_LABEL()).names(props.people).previews(props.resources).times(props.times).unread(Vec::<u32>::new()).marks(Vec::<u32>::new()).labels(split(copy::AR_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { AccessRequestQueueVariant::Rows => ConversationListVariant::Rows, AccessRequestQueueVariant::Dense => ConversationListVariant::Dense }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            callout().title(Prop::bind(move || pick(props.resources.get()))).body(Prop::bind(move || pick(props.reasons.get()))).variant(CalloutVariant::Note)
                        )
                        .child(
                            radio_group().label(copy::AR_GRANT()).items(split(copy::AR_ROLES())).value(Prop::bind(move || role.get())).size(Size::Small).on_change(move |i: &u32| role.set(*i))
                        )
                        .child(
                            button_group().label(copy::AR_ANSWER()).items(split(copy::AR_KEYS())).size(Size::Small)
                                .on_press(move |i: &u32| cx.emit(if *i == 0 { AccessRequestQueueEvent::Approve(at.get(), role.get()) } else { AccessRequestQueueEvent::Deny(at.get()) }))
                        )
                )
        })
    })
}
