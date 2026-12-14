//! 1956 ActiveSessions: where you are signed in: each device with its place and last use, this one stamped, a sign-out key for each and a held key that signs out all the others. (compose 514165b9)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CaptionVariant, DataTableVariant, HoldButtonVariant, Size, StackVariant, badge, button, caption, data_table, hold_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ActiveSessions`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ActiveSessionsProps {
    /// The devices signed in.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// Where each is.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// When each was last used.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// This device's index.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A ledger or striped table.
    #[prop(default)]
    pub variant: Prop<ActiveSessionsVariant>,
}

/// The looks of [`ActiveSessions`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ActiveSessionsVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Stripes.
    Striped,
}

/// What a [`ActiveSessions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActiveSessionsEvent {
    /// A device was signed out.
    #[args(device)]
    SignOut(u32),
    /// Every other device was signed out.
    SignOutAll,
}

/// where you are signed in: each device with its place and last use, this one stamped, a sign-out key for each and a held key that signs out all the others.
#[component]
pub fn ActiveSessions(props: ActiveSessionsProps, cx: Scope<ActiveSessionsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let chosen = signal(None::<u32>);
            let act = dynamic(move || match chosen.get() {
              Some(i) if i != props.current.get() => button().label(SharedString::from(copy::AX_OUT().replace("{device}", &props.devices.with(|d| d.get(i as usize).cloned().unwrap_or_default())))).variant(ButtonVariant::Outline).size(Size::Small)
                .on_press(move || { chosen.set(None); cx.emit(ActiveSessionsEvent::SignOut(i)) }).into_element(),
              Some(_) => badge().label(copy::AX_THIS()).variant(BadgeVariant::Accent).size(Size::Small).into_element(),
              None => caption().text(copy::AX_PICK()).variant(CaptionVariant::Note).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::AX_LABEL()).columns(split(copy::AX_COLUMNS())).empty(copy::AX_EMPTY()).sort(copy::AX_SORT())
                        .rows(Prop::bind(move || props.devices.with(|d| d.iter().enumerate().map(|(i, n)| vec![if i as u32 == props.current.get() { SharedString::from(copy::AX_MARK().replace("{device}", n)) } else { n.clone() }, props.places.with(|p| p.get(i).cloned().unwrap_or_default()), props.times.with(|t| t.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ActiveSessionsVariant::Ledger => DataTableVariant::Ledger, ActiveSessionsVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| chosen.set(Some(*i)))
                )
                .child(
                    act
                )
                .child(
                    hold_button().label(copy::AX_ALL()).variant(HoldButtonVariant::Erase).on_confirm(move || cx.emit(ActiveSessionsEvent::SignOutAll))
                )
        })
    })
}
