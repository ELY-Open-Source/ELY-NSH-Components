//! 0816 LaneProfitability: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{lane_profitability};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lane_profitability().lanes(vec!["OSL-BGO".into(), "OSL-TRD".into()]).volumes(vec![120.0, 80.0]).margins(vec![4.0, 11.5]).revenue(vec![98000.0, 61000.0]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn lane_profitability_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:11.5").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LN_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("LN_DOWN".into(), "QV1S0".into()), ("LN_EMPTY".into(), "QV2S0".into()), ("LN_KEYS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("LN_PLOT".into(), "QV4S0".into()), ("LN_SERIES".into(), "QV5S0 | QV5S1".into()), ("LN_SORT".into(), "QV6S0".into()), ("LN_TABLE".into(), "QV7S0".into()), ("LN_TRIGGER".into(), "QV8S0 {name} {field}".into()), ("LN_UNITS".into(), "QV9S0 | QV9S1".into()), ("LN_UP".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lane_profitability().lanes(vec!["OSL-BGO".into(), "OSL-TRD".into()]).volumes(vec![120.0, 80.0]).margins(vec![4.0, 11.5]).revenue(vec![98000.0, 61000.0]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lane_profitability().lanes(vec!["OSL-BGO".into(), "OSL-TRD".into()]).volumes(vec![120.0, 80.0]).margins(vec![4.0, 11.5]).revenue(vec![98000.0, 61000.0]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn lane_profitability_overrides_copy() {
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
