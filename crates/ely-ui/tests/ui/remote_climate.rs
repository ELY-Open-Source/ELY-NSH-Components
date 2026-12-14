//! 1712 RemoteClimate: generated from compose; renders and answers its checks.

use ely_nsh_car::{remote_climate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(remote_climate().celsius(21.0).on_change(move |v: &bool| said.set(format!("climate {v}").into())))))
}

#[test]
fn remote_climate_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Cabin climate/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:climate true").unwrap(), "missing {}; on screen: {:?}", "text:said:climate true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RC_EXTRAS".into(), "QV0S0".into()), ("RC_ITEMS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("RC_LABEL".into(), "QV2S0".into()), ("RC_OFF".into(), "QV3S0".into()), ("RC_ON".into(), "QV4S0".into()), ("RC_TARGET".into(), "QV5S0".into()), ("RC_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(remote_climate().celsius(21.0).on_change(move |v: &bool| said.set(format!("climate {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(remote_climate().celsius(21.0).on_change(move |v: &bool| said.set(format!("climate {v}").into())))))
}

#[test]
fn remote_climate_overrides_copy() {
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
