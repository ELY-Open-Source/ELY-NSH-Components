//! 1209 IncidentCommand: the room for a live incident: its title and severity, who holds the commander, comms and ops roles, the task checklist, the running log of updates, and a hold key to resolve it. (compose 82517136)

use ely_nsh_base::{BadgeVariant, CheckboxGroupVariant, CommentThreadVariant, DescriptionListVariant, HoldButtonVariant, PanelVariant, Size, badge, checkbox_group, comment_thread, description_list, hold_button, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IncidentCommand`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IncidentCommandProps {
    /// The incident.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// 1 to 4, 1 the worst.
    #[prop(default)]
    pub severity: Prop<u32>,
    /// Commander, comms, ops.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// The checklist.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// Each update's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The updates, oldest first.
    #[prop(default)]
    pub updates: Prop<Vec<SharedString>>,
    /// Each update's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A thread or margin log.
    #[prop(default)]
    pub variant: Prop<IncidentCommandVariant>,
}

/// The looks of [`IncidentCommand`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IncidentCommandVariant {
    /// A thread.
    #[default]
    Thread,
    /// Margin notes.
    Margin,
}

/// What a [`IncidentCommand`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncidentCommandEvent {
    /// An update was posted.
    #[args(text)]
    Update(String),
    /// The incident was resolved.
    Resolve,
}

/// the room for a live incident: its title and severity, who holds the commander, comms and ops roles, the task checklist, the running log of updates, and a hold key to resolve it.
#[component]
pub fn IncidentCommand(props: IncidentCommandProps, cx: Scope<IncidentCommandEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let done = signal(Vec::<SharedString>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let sev = move || SharedString::from(copy::IC_SEV().replace("{n}", &props.severity.get().clamp(1, 4).to_string()));
            panel().title(props.title).meta(Prop::bind(sev)).variant(PanelVariant::Ruled)
                .child(
                    badge().label(Prop::bind(sev)).size(Size::Small).variant(Prop::bind(move || if props.severity.get() <= 1 { BadgeVariant::Live } else { BadgeVariant::Accent }))
                )
                .child(
                    description_list().title(copy::IC_ROLES()).terms(split(copy::IC_ROLE_NAMES())).details(props.roles).variant(DescriptionListVariant::Cells)
                )
                .child(
                    checkbox_group().label(copy::IC_TASKS()).items(props.tasks).value(Prop::bind(move || done.get())).variant(CheckboxGroupVariant::List).size(Size::Small)
                        .on_change(move |v: &Vec<String>| done.set(v.iter().map(|x| SharedString::from(x.clone())).collect()))
                )
                .child(
                    comment_thread().label(copy::IC_LOG()).authors(props.authors).comments(props.updates).times(props.times).labels(split(copy::IC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { IncidentCommandVariant::Thread => CommentThreadVariant::Thread, IncidentCommandVariant::Margin => CommentThreadVariant::Margin }))
                        .on_reply(move |t: &String| cx.emit(IncidentCommandEvent::Update(t.clone())))
                )
                .child(
                    hold_button().label(copy::IC_RESOLVE()).variant(HoldButtonVariant::Confirm).size(Size::Small).on_confirm(move || cx.emit(IncidentCommandEvent::Resolve))
                )
        })
    })
}
