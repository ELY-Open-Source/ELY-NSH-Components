//! 1517 FridgePanel: generated from compose; renders and answers its checks.

use ely_nsh_home::{fridge_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fridge_panel().fridge(4.0).freezer(-18.0).on_fast(move |v: &bool| said.set(format!("fast {v}").into())))))
}

#[test]
fn fridge_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAST COOL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fast true").unwrap(), "missing {}; on screen: {:?}", "text:said:fast true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FR_DEGREES".into(), "QV0S0 {value}".into()), ("FR_DOOR".into(), "QV1S0".into()), ("FR_DOOR_OPEN".into(), "QV2S0".into()), ("FR_DOOR_SHUT".into(), "QV3S0".into()), ("FR_FAST".into(), "QV4S0".into()), ("FR_FREEZER".into(), "QV5S0".into()), ("FR_FRIDGE".into(), "QV6S0".into()), ("FR_HINT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fridge_panel().fridge(4.0).freezer(-18.0).on_fast(move |v: &bool| said.set(format!("fast {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fridge_panel().fridge(4.0).freezer(-18.0).on_fast(move |v: &bool| said.set(format!("fast {v}").into())))))
}

#[test]
fn fridge_panel_overrides_copy() {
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
