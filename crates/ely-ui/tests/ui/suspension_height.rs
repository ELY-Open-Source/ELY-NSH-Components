//! 1684 SuspensionHeight: generated from compose; renders and answers its checks.

use ely_nsh_car::{suspension_height};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(suspension_height().height(2.0).clearance(165.0).on_auto(move |v: &bool| said.set(format!("auto {v}").into())))))
}

#[test]
fn suspension_height_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Auto lower/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:auto true").unwrap(), "missing {}; on screen: {:?}", "text:said:auto true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SU_AUTO".into(), "QV0S0".into()), ("SU_CLEARANCE".into(), "QV1S0".into()), ("SU_HEIGHT".into(), "QV2S0".into()), ("SU_HINT".into(), "QV3S0".into()), ("SU_OFF".into(), "QV4S0".into()), ("SU_ON".into(), "QV5S0".into()), ("SU_STEP".into(), "QV6S0 {value}".into()), ("SU_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(suspension_height().height(2.0).clearance(165.0).on_auto(move |v: &bool| said.set(format!("auto {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(suspension_height().height(2.0).clearance(165.0).on_auto(move |v: &bool| said.set(format!("auto {v}").into())))))
}

#[test]
fn suspension_height_overrides_copy() {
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
