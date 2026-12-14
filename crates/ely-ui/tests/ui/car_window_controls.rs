//! 1677 CarWindowControls: generated from compose; renders and answers its checks.

use ely_nsh_car::{car_window_controls};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_window_controls().open(vec![0.0, 20.0, 0.0, 0.0]).on_all(move |i: &u32| said.set(format!("all {i}").into())))))
}

#[test]
fn car_window_controls_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLOSE ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all 0").unwrap(), "missing {}; on screen: {:?}", "text:said:all 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WN_ACTIONS".into(), "QV0S0 | QV0S1".into()), ("WN_ALL".into(), "QV1S0".into()), ("WN_PERCENT".into(), "QV2S0 {value}".into()), ("WN_WINDOWS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_window_controls().open(vec![0.0, 20.0, 0.0, 0.0]).on_all(move |i: &u32| said.set(format!("all {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_window_controls().open(vec![0.0, 20.0, 0.0, 0.0]).on_all(move |i: &u32| said.set(format!("all {i}").into())))))
}

#[test]
fn car_window_controls_overrides_copy() {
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
