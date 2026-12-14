//! 2118 StatAllocation: generated from compose; renders and answers its checks.

use ely_nsh_game::{stat_allocation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stat_allocation().base(vec![5, 5, 5, 5, 5, 5]).points(3).on_confirm(move |v: &Vec<u32>| said.set(format!("set {v:?}").into())))))
}

#[test]
fn stat_allocation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/^Increase STR$/").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:set [6, 5, 5, 5, 5, 5]").unwrap(), "missing {}; on screen: {:?}", "text:said:set [6, 5, 5, 5, 5, 5]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SA_CONFIRM".into(), "QV0S0".into()), ("SA_LEFT".into(), "QV1S0 {n}".into()), ("SA_LESS".into(), "QV2S0 {name}".into()), ("SA_MORE".into(), "QV3S0 {name}".into()), ("SA_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into()), ("SA_RESET".into(), "QV5S0".into()), ("SA_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stat_allocation().base(vec![5, 5, 5, 5, 5, 5]).points(3).on_confirm(move |v: &Vec<u32>| said.set(format!("set {v:?}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stat_allocation().base(vec![5, 5, 5, 5, 5, 5]).points(3).on_confirm(move |v: &Vec<u32>| said.set(format!("set {v:?}").into())))))
}

#[test]
fn stat_allocation_overrides_copy() {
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
