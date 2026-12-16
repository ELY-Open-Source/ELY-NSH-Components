//! 0588 AccountClosureRequest: closing a bank account: which one, why, where its balance goes, a warning of what stops, signed to request it. (compose e926d1c2)

use ely_nsh_base::{CalloutVariant, FormVariant, RadioGroupVariant, SelectItem, SignaturePadVariant, Size, callout, form, radio_group, select, signature_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccountClosureRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccountClosureRequestProps {
    /// The accounts that can be closed.
    #[prop(default)]
    pub accounts: Prop<Vec<SharedString>>,
    /// Where the balance can go.
    #[prop(default)]
    pub destinations: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<AccountClosureRequestVariant>,
}

/// The looks of [`AccountClosureRequest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccountClosureRequestVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`AccountClosureRequest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccountClosureRequestEvent {
    /// Closing was requested.
    #[args(account, reason, destination)]
    Submit(u32, u32, u32),
}

/// closing a bank account: which one, why, where its balance goes, a warning of what stops, signed to request it.
#[component]
pub fn AccountClosureRequest(props: AccountClosureRequestProps, cx: Scope<AccountClosureRequestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let account = signal(Option::<SharedString>::None);
            let reason = signal(0u32);
            let destination = signal(0u32);
            let signed = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.accounts.with(|a| a.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let problem = move || if account.with(Option::is_none) { copy::XR_PICK() } else if signed.get() == 0 { copy::XR_SIGN_FIRST() } else { SharedString::default() };
            form().title(copy::XR_TITLE()).submit(copy::XR_SUBMIT())
                .invalid(Prop::bind(move || !problem().is_empty())).message(Prop::bind(move || SharedString::from(problem())))
                .variant(Prop::bind(move || match props.variant.get() { AccountClosureRequestVariant::Sheet => FormVariant::Sheet, AccountClosureRequestVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(AccountClosureRequestEvent::Submit(account.with(|a| a.as_ref().and_then(|v| v.parse().ok()).unwrap_or_default()), reason.get(), destination.get())))
                .child(
                    select().label(copy::XR_ACCOUNT()).items(Prop::bind(items)).value(Prop::bind(move || account.get())).placeholder(copy::XR_ACCOUNT_PICK())
                        .on_change(move |v: &String| account.set(Some(v.clone().into())))
                )
                .child(
                    radio_group().label(copy::XR_REASON()).items(split(copy::XR_REASONS())).value(Prop::bind(move || reason.get())).variant(RadioGroupVariant::List)
                        .on_change(move |i: &u32| reason.set(*i))
                )
                .child(
                    radio_group().label(copy::XR_DESTINATION()).items(props.destinations).value(Prop::bind(move || destination.get())).variant(RadioGroupVariant::Card)
                        .on_change(move |i: &u32| destination.set(*i))
                )
                .child(
                    callout().title(copy::XR_WARN()).body(copy::XR_WARN_BODY()).variant(CalloutVariant::Warning)
                )
                .child(
                    signature_pad().label(copy::XR_SIGNATURE()).prompt(copy::XR_SIGN()).clear(copy::XR_SIGN_CLEAR()).undo(copy::XR_SIGN_UNDO()).signed(copy::XR_SIGNED()).baseline(copy::XR_BASELINE()).variant(SignaturePadVariant::Line).size(Size::Small)
                        .on_change(move |n: &u32| signed.set(*n))
                )
        })
    })
}
