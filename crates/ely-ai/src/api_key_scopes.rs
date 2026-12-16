//! 2631 ApiKeyScopes: one API key: the key masked with a key to copy it, the scopes it may use, the day it expires, and a key to revoke it that asks first. (compose 20975926)

use ely_nsh_base::{ChipSelectVariant, CodeVariant, CopyButtonVariant, DatePickerVariant, InlineConfirmVariant, Size, StackVariant, chip_select, code, copy_button, date_picker, inline_confirm, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApiKeyScopes`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApiKeyScopesProps {
    /// The key, masked.
    #[prop(default)]
    pub key: Prop<SharedString>,
    /// The scopes it can have.
    #[prop(default)]
    pub scopes: Prop<Vec<SharedString>>,
    /// The scopes it has.
    #[prop(default)]
    pub granted: Prop<Vec<SharedString>>,
    /// The day it expires.
    #[prop(default)]
    pub expires: Prop<SharedString>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<ApiKeyScopesVariant>,
}

/// The looks of [`ApiKeyScopes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApiKeyScopesVariant {
    /// Outline.
    #[default]
    Outline,
    /// Accent.
    Accent,
}

/// What a [`ApiKeyScopes`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApiKeyScopesEvent {
    /// The scopes changed.
    #[args(scopes)]
    Scopes(Vec<String>),
    /// The expiry changed.
    #[args(day)]
    Expiry(String),
    /// The key was revoked.
    Revoke,
}

/// one API key: the key masked with a key to copy it, the scopes it may use, the day it expires, and a key to revoke it that asks first.
#[component]
pub fn ApiKeyScopes(props: ApiKeyScopesProps, cx: Scope<ApiKeyScopesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            code().text(props.key).variant(CodeVariant::Ink)
                        )
                        .child(
                            copy_button().value(props.key).label(copy::AK_COPY()).variant(CopyButtonVariant::Quiet).size(Size::Small)
                        )
                )
                .child(
                    chip_select().label(copy::AK_SCOPES()).items(props.scopes).value(props.granted).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ApiKeyScopesVariant::Outline => ChipSelectVariant::Outline, ApiKeyScopesVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| cx.emit(ApiKeyScopesEvent::Scopes(v.clone())))
                )
                .child(
                    date_picker().label(copy::AK_EXPIRES()).value(props.expires).keys(split(copy::AK_KEYS())).weekdays(split(copy::AK_WEEKDAYS())).months(split(copy::AK_MONTHS())).variant(DatePickerVariant::Single).size(Size::Small)
                        .on_change(move |v: &String| cx.emit(ApiKeyScopesEvent::Expiry(v.clone())))
                )
                .child(
                    inline_confirm().action(copy::AK_REVOKE()).prompt(copy::AK_ASK()).confirm(copy::AK_YES()).cancel(copy::AK_NO()).done(copy::AK_DONE()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                        .on_confirm(move || cx.emit(ApiKeyScopesEvent::Revoke))
                )
        })
    })
}
