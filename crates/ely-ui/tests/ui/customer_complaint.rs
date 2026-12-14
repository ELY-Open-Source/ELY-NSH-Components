//! 2260 CustomerComplaint: generated from compose; renders and answers its checks.

use ely_nsh_industry::{customer_complaint};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(customer_complaint().customer("Nordtek AB").product("Pump PX-40").text("Seal weeps after 200 h").stage(1).on_respond(move || said.set("respond".into())))))
}

#[test]
fn customer_complaint_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Seal weeps after 200 h").unwrap(), "missing {}; on screen: {:?}", "text:Seal weeps after 200 h", app.screen().texts());
    app.press("text:RESPOND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:respond").unwrap(), "missing {}; on screen: {:?}", "text:said:respond", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CC_COMPLETE".into(), "QV0S0".into()), ("CC_CURRENT".into(), "QV1S0".into()), ("CC_RESPOND".into(), "QV2S0".into()), ("CC_STAGES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CC_STEP".into(), "QV4S0 {n} {total} {name} {state}".into()), ("CC_UPCOMING".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(customer_complaint().customer("Nordtek AB").product("Pump PX-40").text("Seal weeps after 200 h").stage(1).on_respond(move || said.set("respond".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(customer_complaint().customer("Nordtek AB").product("Pump PX-40").text("Seal weeps after 200 h").stage(1).on_respond(move || said.set("respond".into())))))
}

#[test]
fn customer_complaint_overrides_copy() {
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
