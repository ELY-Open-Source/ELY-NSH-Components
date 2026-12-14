//! 1742 TipDriver: generated from compose; renders and answers its checks.

use ely_nsh_travel::{tip_driver};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tip_driver().fare(20.0).on_tip(move |v: &f64| said.set(format!("tip {v}").into())))))
}

#[test]
fn tip_driver_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:15%").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/3\\.00/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tip 3").unwrap(), "missing {}; on screen: {:?}", "text:said:tip 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TD_ADD".into(), "QV0S0 {amount}".into()), ("TD_CURRENCY".into(), "QV1S0".into()), ("TD_CUSTOM".into(), "QV2S0".into()), ("TD_LABEL".into(), "QV3S0".into()), ("TD_SHARES".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tip_driver().fare(20.0).on_tip(move |v: &f64| said.set(format!("tip {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tip_driver().fare(20.0).on_tip(move |v: &f64| said.set(format!("tip {v}").into())))))
}

#[test]
fn tip_driver_overrides_copy() {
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
