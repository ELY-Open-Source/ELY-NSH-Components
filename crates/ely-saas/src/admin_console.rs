//! 1156 AdminConsole: the staff's view of any customer: an account found by name, its owner and plan on a card with figures, a menu of support actions, and the log of what staff did. (compose ffc44666)

use ely_nsh_base::{LogViewerVariant, MenuEvent, MenuVariant, SelectItem, Size, StackVariant, UserCardVariant, combobox, log_viewer, menu, stack, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AdminConsole`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AdminConsoleProps {
    /// The accounts.
    #[prop(default)]
    pub accounts: Prop<Vec<SharedString>>,
    /// Each account's owner.
    #[prop(default)]
    pub owners: Prop<Vec<SharedString>>,
    /// Each account's plan.
    #[prop(default)]
    pub plans: Prop<Vec<SharedString>>,
    /// Each account's seats.
    #[prop(default)]
    pub seats: Prop<Vec<u32>>,
    /// The staff log, oldest first, each `LEVEL: message`.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// A console or bare log.
    #[prop(default)]
    pub variant: Prop<AdminConsoleVariant>,
}

/// The looks of [`AdminConsole`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AdminConsoleVariant {
    /// A console.
    #[default]
    Console,
    /// Bare.
    Bare,
}

/// What a [`AdminConsole`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AdminConsoleEvent {
    /// A support action was chosen.
    #[args(account, group, action)]
    Act(u32, u32, u32),
}

/// the staff's view of any customer: an account found by name, its owner and plan on a card with figures, a menu of support actions, and the log of what staff did.
#[component]
pub fn AdminConsole(props: AdminConsoleProps, cx: Scope<AdminConsoleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let chosen = signal(None::<SharedString>);
            let query = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move || chosen.get().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
            stack().variant(StackVariant::Column)
                .child(
                    combobox().label(copy::AC_FIND()).placeholder(copy::AC_FIND_HINT()).empty(copy::AC_NONE()).value(Prop::bind(move || chosen.get())).size(Size::Small)
                        .items(Prop::bind(move || props.accounts.with(|a| a.iter().enumerate().filter(|(_, x)| x.to_lowercase().contains(&query.get().to_lowercase())).map(|(i, x)| SelectItem::new(i.to_string(), x.clone())).collect::<Vec<_>>())))
                        .on_query(move |v: &String| query.set(v.clone())).on_change(move |v: &String| chosen.set(Some(v.clone().into())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            user_card().name(Prop::bind(move || props.accounts.with(|a| a.get(at()).cloned().unwrap_or_default()))).bio(Prop::bind(move || props.owners.with(|o| o.get(at()).cloned().unwrap_or_default())))
                                .stats(split(copy::AC_STATS())).labels(split(copy::AC_CARD_WORDS())).presence(1).variant(UserCardVariant::Card)
                                .values(Prop::bind(move || vec![props.plans.with(|p| p.get(at()).cloned().unwrap_or_default()), SharedString::from(props.seats.with(|s| s.get(at()).copied().unwrap_or(0)).to_string())]))
                        )
                        .child(
                            menu().label(copy::AC_ACTIONS()).trigger(copy::AC_ACTIONS()).groups(split(copy::AC_GROUPS())).items(Prop::bind(move || vec![split(copy::AC_ACCOUNT_ACTIONS()), split(copy::AC_USER_ACTIONS())])).danger(Prop::bind(move || vec![SharedString::from(copy::AC_DANGER())])).variant(MenuVariant::Button)
                                .on_select(move |e: &MenuEvent| { let MenuEvent::Select(g, i) = e; cx.emit(AdminConsoleEvent::Act(at() as u32, *g, *i)) })
                        )
                )
                .child(
                    log_viewer().label(copy::AC_LOG()).lines(props.lines).placeholder(copy::AC_LOG_HINT()).levels(split(copy::AC_LEVELS())).follow(copy::AC_FOLLOW()).paused(copy::AC_PAUSED())
                        .variant(Prop::bind(move || match props.variant.get() { AdminConsoleVariant::Console => LogViewerVariant::Console, AdminConsoleVariant::Bare => LogViewerVariant::Bare }))
                )
        })
    })
}
