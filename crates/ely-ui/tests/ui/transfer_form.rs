//! 0494 TransferForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{transfer_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_form().accounts(vec!["CHECKING".into()]).payees(vec!["ANA".into()]).available(50.0)))
}

#[test]
fn transfer_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select source and target.").unwrap(), "missing {}; on screen: {:?}", "text:Select source and target.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_AMOUNT".into(), "QV0S0".into()), ("TF_AVAILABLE".into(), "QV1S0 {amount}".into()), ("TF_FROM".into(), "QV2S0".into()), ("TF_FROM_PICK".into(), "QV3S0".into()), ("TF_NOTE".into(), "QV4S0".into()), ("TF_NOTE_HINT".into(), "QV5S0".into()), ("TF_OVER".into(), "QV6S0".into()), ("TF_PICK".into(), "QV7S0".into()), ("TF_SEND".into(), "QV8S0".into()), ("TF_TITLE".into(), "QV9S0".into()), ("TF_TO".into(), "QV10S0".into()), ("TF_TO_PICK".into(), "QV11S0".into()), ("TF_WHEN".into(), "QV12S0".into()), ("TF_WHENS".into(), "QV13S0 | QV13S1 | QV13S2".into()), ("TF_ZERO".into(), "QV14S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_form().accounts(vec!["CHECKING".into()]).payees(vec!["ANA".into()]).available(50.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_form().accounts(vec!["CHECKING".into()]).payees(vec!["ANA".into()]).available(50.0)))
}

#[test]
fn transfer_form_overrides_copy() {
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
