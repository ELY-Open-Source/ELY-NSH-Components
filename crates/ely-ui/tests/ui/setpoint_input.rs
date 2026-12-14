//! 2192 SetpointInput: generated from compose; renders and answers its checks.

use ely_nsh_industry::{setpoint_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(setpoint_input().tag("TIC-201").setpoint(80.0).pv(78.5).min(20.0).max(120.0).unit("°C").on_apply(move |v: &f64| said.set(format!("sp {v}").into())))))
}

#[test]
fn setpoint_input_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TIC-201").unwrap(), "missing {}; on screen: {:?}", "text:TIC-201", app.screen().texts());
    assert!(app.screen().matches("text:/-1\\.5/").unwrap(), "missing {}; on screen: {:?}", "text:/-1\\.5/", app.screen().texts());
    app.press("text:APPLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sp 80").unwrap(), "missing {}; on screen: {:?}", "text:said:sp 80", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SI_DEVIATION".into(), "QV0S0 {n} {unit}".into()), ("SI_PV".into(), "QV1S0".into()), ("SI_SEND".into(), "QV2S0".into()), ("SI_SETPOINT".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(setpoint_input().tag("TIC-201").setpoint(80.0).pv(78.5).min(20.0).max(120.0).unit("°C").on_apply(move |v: &f64| said.set(format!("sp {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(setpoint_input().tag("TIC-201").setpoint(80.0).pv(78.5).min(20.0).max(120.0).unit("°C").on_apply(move |v: &f64| said.set(format!("sp {v}").into())))))
}

#[test]
fn setpoint_input_overrides_copy() {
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
