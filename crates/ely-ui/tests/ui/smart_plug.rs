//! 1509 SmartPlug: generated from compose; renders and answers its checks.

use ely_nsh_home::{smart_plug};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smart_plug().name("Kettle").watts(1840.0).today(vec![0.0, 1840.0]).on_power(move |v: &bool| said.set(format!("power {v}").into())))))
}

#[test]
fn smart_plug_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/kettle/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:power true").unwrap(), "missing {}; on screen: {:?}", "text:said:power true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SP_NOW".into(), "QV0S0".into()), ("SP_OFF".into(), "QV1S0".into()), ("SP_ON".into(), "QV2S0".into()), ("SP_TODAY".into(), "QV3S0".into()), ("SP_WATTS".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smart_plug().name("Kettle").watts(1840.0).today(vec![0.0, 1840.0]).on_power(move |v: &bool| said.set(format!("power {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smart_plug().name("Kettle").watts(1840.0).today(vec![0.0, 1840.0]).on_power(move |v: &bool| said.set(format!("power {v}").into())))))
}

#[test]
fn smart_plug_overrides_copy() {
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
