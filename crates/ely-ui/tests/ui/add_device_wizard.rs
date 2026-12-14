//! 1596 AddDeviceWizard: generated from compose; renders and answers its checks.

use ely_nsh_home::{add_device_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(add_device_wizard().on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn add_device_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Pick device type.").unwrap(), "missing {}; on screen: {:?}", "text:Pick device type.", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WZ_BACK".into(), "QV0S0".into()), ("WZ_FINISH".into(), "QV1S0".into()), ("WZ_HINTS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("WZ_NEXT".into(), "QV3S0".into()), ("WZ_STEP".into(), "QV4S0 {n} {total} {name}".into()), ("WZ_STEPS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(add_device_wizard().on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(add_device_wizard().on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn add_device_wizard_overrides_copy() {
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
