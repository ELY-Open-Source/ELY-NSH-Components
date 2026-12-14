//! 0864 WardRoundList: the patients to see on a ward round, in bed order or sickest first, each ticked when seen with a line on what to look at, and how many are left. (compose 3d84b62d)

use ely_nsh_base::{BadgeVariant, CheckboxGroupVariant, Size, StackVariant, badge, checkbox_group, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WardRoundList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WardRoundListProps {
    /// Each patient: bed and name.
    #[prop(default)]
    pub patients: Prop<Vec<SharedString>>,
    /// What to look at for each.
    #[prop(default)]
    pub issues: Prop<Vec<SharedString>>,
    /// Each one's acuity, higher is sicker.
    #[prop(default)]
    pub acuity: Prop<Vec<u32>>,
    /// Rows or cards.
    #[prop(default)]
    pub variant: Prop<WardRoundListVariant>,
}

/// The looks of [`WardRoundList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WardRoundListVariant {
    /// Rows.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`WardRoundList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WardRoundListEvent {
    /// The seen patients changed.
    #[args(seen)]
    Seen(Vec<String>),
}

/// the patients to see on a ward round, in bed order or sickest first, each ticked when seen with a line on what to look at, and how many are left.
#[component]
pub fn WardRoundList(props: WardRoundListProps, cx: Scope<WardRoundListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let order = signal(0u32);
            let seen = signal(Vec::<String>::new());
            let sorted = move || { let mut k = (0..props.patients.with(|p| p.len())).collect::<Vec<_>>(); if order.get() == 1 { props.acuity.with(|a| k.sort_by_key(|i| std::cmp::Reverse(a.get(*i).copied().unwrap_or(0)))) } k };
            let left = move || SharedString::from(copy::WL_LEFT().replace("{n}", &(props.patients.with(|p| p.len()) - seen.with(|s| s.len())).to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::WL_ORDER()).items(split(copy::WL_ORDERS())).value(Prop::bind(move || order.get())).on_change(move |i: &u32| order.set(*i)).size(Size::Small)
                        )
                        .child(
                            badge().label(Prop::bind(left)).announce(Prop::bind(left)).variant(BadgeVariant::Ink)
                        )
                )
                .child(
                    checkbox_group().label(copy::WL_TITLE())
                        .items(Prop::bind(move || { let k = sorted(); props.patients.with(|p| k.iter().map(|i| p[*i].clone()).collect::<Vec<_>>()) }))
                        .hints(Prop::bind(move || { let k = sorted(); props.issues.with(|x| k.iter().map(|i| x.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>()) }))
                        .value(Prop::bind(move || seen.with(|s| s.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { WardRoundListVariant::List => CheckboxGroupVariant::List, WardRoundListVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| { seen.set(v.clone()); cx.emit(WardRoundListEvent::Seen(v.clone())) })
                )
        })
    })
}
