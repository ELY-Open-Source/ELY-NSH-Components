//! 0575 AccountTypeChooser: choosing an account: the types on a segmented strip with their monthly fee, the chosen one's features listed, then continue. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, SegmentedNavVariant, StackVariant, button, description_list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccountTypeChooser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccountTypeChooserProps {
    /// The account types.
    #[prop(default)]
    pub types: Prop<Vec<SharedString>>,
    /// Each type's monthly fee, as the caller writes it.
    #[prop(default)]
    pub fees: Prop<Vec<SharedString>>,
    /// Interest, cards, cash withdrawals and overdraft per type.
    #[prop(default)]
    pub features: Prop<Vec<Vec<SharedString>>>,
    /// A strip or open segments.
    #[prop(default)]
    pub variant: Prop<AccountTypeChooserVariant>,
}

/// The looks of [`AccountTypeChooser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccountTypeChooserVariant {
    /// A ruled strip.
    #[default]
    Strip,
    /// Open segments.
    Open,
}

/// What a [`AccountTypeChooser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccountTypeChooserEvent {
    /// A type was chosen.
    #[args(index)]
    Choose(u32),
}

/// choosing an account: the types on a segmented strip with their monthly fee, the chosen one's features listed, then continue.
#[component]
pub fn AccountTypeChooser(props: AccountTypeChooserProps, cx: Scope<AccountTypeChooserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let current = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::AT_LABEL()).items(props.types).counts(props.fees).current(Prop::bind(move || current.get()))
                        .variant(Prop::bind(move || match props.variant.get() { AccountTypeChooserVariant::Strip => SegmentedNavVariant::Strip, AccountTypeChooserVariant::Open => SegmentedNavVariant::Open }))
                        .on_change(move |i: &u32| current.set(*i))
                )
                .child(
                    description_list().title(copy::AT_FEATURES()).terms(split(copy::AT_FEATURE_NAMES())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || props.features.with(|f| f.get(current.get() as usize).cloned().unwrap_or_default())))
                )
                .child(
                    button().label(copy::AT_CONTINUE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(AccountTypeChooserEvent::Choose(current.get())))
                )
        })
    })
}
