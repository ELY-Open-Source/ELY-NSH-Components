//! 1084 InviteMembersDialog: generated from compose; renders and answers its checks.

use ely_nsh_saas::{invite_members_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_members_dialog().open(true).seats(3).variant(ely_nsh_saas::InviteMembersDialogVariant::Inline).on_cancel(move || said.set("cancel".into()))))
}

#[test]
fn invite_members_dialog_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ROLE").unwrap(), "missing {}; on screen: {:?}", "text:ROLE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IM_BODY".into(), "QV0S0 {n}".into()), ("IM_TITLE".into(), "QV1S0".into()), ("IM_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 {n} | QV2S7 | QV2S8 | QV2S9 | QV2S10 {email}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_members_dialog().open(true).seats(3).variant(ely_nsh_saas::InviteMembersDialogVariant::Inline).on_cancel(move || said.set("cancel".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_members_dialog().open(true).seats(3).variant(ely_nsh_saas::InviteMembersDialogVariant::Inline).on_cancel(move || said.set("cancel".into()))))
}

#[test]
fn invite_members_dialog_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
