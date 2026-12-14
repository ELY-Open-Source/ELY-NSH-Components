//! 1105 UpgradeDialog: generated from compose; renders and answers its checks.

use ely_nsh_saas::{upgrade_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(upgrade_dialog().open(true).plans(vec!["Business".into(), "Enterprise".into()]).prices(vec!["USD 30".into(), "USD 60".into()]).today(vec!["USD 12.40".into(), "USD 31.00".into()]).on_upgrade(move |i: &u32| said.set(format!("up {i}").into()))))
}

#[test]
fn upgrade_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ENTERPRISE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:USD 31.00").unwrap(), "missing {}; on screen: {:?}", "text:USD 31.00", app.screen().texts());
    app.press("text:CONFIRM UPGRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:up 1").unwrap(), "missing {}; on screen: {:?}", "text:said:up 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("UD_CHARGES".into(), "QV0S0".into()), ("UD_CONFIRM".into(), "QV1S0".into()), ("UD_PLAN".into(), "QV2S0".into()), ("UD_TERMS".into(), "QV3S0 | QV3S1".into()), ("UD_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(upgrade_dialog().open(true).plans(vec!["Business".into(), "Enterprise".into()]).prices(vec!["USD 30".into(), "USD 60".into()]).today(vec!["USD 12.40".into(), "USD 31.00".into()]).on_upgrade(move |i: &u32| said.set(format!("up {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(upgrade_dialog().open(true).plans(vec!["Business".into(), "Enterprise".into()]).prices(vec!["USD 30".into(), "USD 60".into()]).today(vec!["USD 12.40".into(), "USD 31.00".into()]).on_upgrade(move |i: &u32| said.set(format!("up {i}").into()))))
}

#[test]
fn upgrade_dialog_overrides_copy() {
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
