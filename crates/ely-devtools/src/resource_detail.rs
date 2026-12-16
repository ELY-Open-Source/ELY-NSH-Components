//! 1236 ResourceDetail: one cloud resource: its name and state, a split key for its actions, and a switch between its facts and its recent activity on a rail. (compose 82517136)

use ely_nsh_base::{BadgeVariant, DescriptionListVariant, HeadingVariant, Size, SplitButtonVariant, StackVariant, TimelineVariant, badge, description_list, heading, segmented_nav, split_button, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ResourceDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResourceDetailProps {
    /// The resource.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// 0 running, 1 stopped, 2 failing.
    #[prop(default)]
    pub state: Prop<u32>,
    /// The facts' names.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// The facts.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// What happened to it, oldest first.
    #[prop(default)]
    pub activity: Prop<Vec<SharedString>>,
    /// When each happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<ResourceDetailVariant>,
}

/// The looks of [`ResourceDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResourceDetailVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`ResourceDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResourceDetailEvent {
    /// An action was chosen: 0 the main one, then the menu's in order.
    #[args(action)]
    Act(u32),
}

/// one cloud resource: its name and state, a split key for its actions, and a switch between its facts and its recent activity on a rail.
#[component]
pub fn ResourceDetail(props: ResourceDetailProps, cx: Scope<ResourceDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tab = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let part = dynamic(move || if tab.get() == 0 {
                description_list().title("").terms(props.terms.get()).details(props.details.get())
                    .variant(match props.variant.get() { ResourceDetailVariant::Rows => DescriptionListVariant::Rows, ResourceDetailVariant::Cells => DescriptionListVariant::Cells }).into_element()
            } else {
                timeline().label(copy::RD_ACTIVITY()).events(props.activity.get()).times(props.times.get()).now(copy::RD_LATEST()).current(props.activity.with(|a| a.len().saturating_sub(1)) as u32).variant(TimelineVariant::Ledger).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Title)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::RD_STATES()).into_iter().nth(props.state.get().min(2) as usize).unwrap_or_default())))
                                .variant(Prop::bind(move || match props.state.get() { 0 => BadgeVariant::Accent, 1 => BadgeVariant::Outline, _ => BadgeVariant::Live }))
                        )
                        .child(
                            split_button().label(copy::RD_MAIN()).items(split(copy::RD_MORE_ITEMS())).more(copy::RD_MORE()).variant(SplitButtonVariant::Outline).size(Size::Small)
                                .on_press(move || cx.emit(ResourceDetailEvent::Act(0)))
                                .on_select(move |i: &u32| cx.emit(ResourceDetailEvent::Act(i + 1)))
                        )
                )
                .child(
                    segmented_nav().label(copy::RD_PARTS()).items(split(copy::RD_TABS())).current(Prop::bind(move || tab.get())).size(Size::Small).on_change(move |i: &u32| tab.set(*i))
                )
                .child(
                    part
                )
        })
    })
}
