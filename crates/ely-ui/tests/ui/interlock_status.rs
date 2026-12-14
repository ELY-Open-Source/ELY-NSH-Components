//! 2201 InterlockStatus: generated from compose; renders and answers its checks.

use ely_nsh_industry::{interlock_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(interlock_status().name("Start permit").conditions(vec!["Guard closed".into(), "Oil pressure".into()]).met(vec![0]))))
}

#[test]
fn interlock_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Guard closed Met/").unwrap(), "missing {}; on screen: {:?}", "label:/Guard closed Met/", app.screen().texts());
    assert!(app.screen().matches("text:Start blocked until all interlock conditions are met.").unwrap(), "missing {}; on screen: {:?}", "text:Start blocked until all interlock conditions are met.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IL_BLOCKED".into(), "QV0S0".into()), ("IL_MET".into(), "QV1S0 {n} {total}".into()), ("IL_NOT".into(), "QV2S0".into()), ("IL_OK".into(), "QV3S0".into()), ("IL_READY".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(interlock_status().name("Start permit").conditions(vec!["Guard closed".into(), "Oil pressure".into()]).met(vec![0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(interlock_status().name("Start permit").conditions(vec!["Guard closed".into(), "Oil pressure".into()]).met(vec![0]))))
}

#[test]
fn interlock_status_overrides_copy() {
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
