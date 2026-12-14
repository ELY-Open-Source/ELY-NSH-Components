//! 2290 ProcessOptimizer: generated from compose; renders and answers its checks.

use ely_nsh_industry::{process_optimizer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(process_optimizer().settings(vec!["Reflux ratio".into()]).values(vec![vec!["2.4".into(), "2.1".into()]]).saving("310 kW").on_apply(move || said.set("apply".into())))))
}

#[test]
fn process_optimizer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/310 kW/").unwrap(), "missing {}; on screen: {:?}", "text:/310 kW/", app.screen().texts());
    app.press("text:APPLY SETPOINTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply").unwrap(), "missing {}; on screen: {:?}", "text:said:apply", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PO_APPLY".into(), "QV0S0".into()), ("PO_COLUMNS".into(), "QV1S0 | QV1S1".into()), ("PO_PICK".into(), "QV2S0".into()), ("PO_SAVING".into(), "QV3S0".into()), ("PO_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(process_optimizer().settings(vec!["Reflux ratio".into()]).values(vec![vec!["2.4".into(), "2.1".into()]]).saving("310 kW").on_apply(move || said.set("apply".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(process_optimizer().settings(vec!["Reflux ratio".into()]).values(vec![vec!["2.4".into(), "2.1".into()]]).saving("310 kW").on_apply(move || said.set("apply".into())))))
}

#[test]
fn process_optimizer_overrides_copy() {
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
