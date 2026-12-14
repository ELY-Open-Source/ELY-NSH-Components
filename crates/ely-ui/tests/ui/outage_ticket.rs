//! 2307 OutageTicket: generated from compose; renders and answers its checks.

use ely_nsh_energy::{outage_ticket};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outage_ticket().id("OT-4471").stage(1).on_stage(move |s: &u32| said.set(format!("stage {s}").into())))))
}

#[test]
fn outage_ticket_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADVANCE STAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stage 2").unwrap(), "missing {}; on screen: {:?}", "text:said:stage 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OT_ADVANCE".into(), "QV0S0".into()), ("OT_COMPLETE".into(), "QV1S0".into()), ("OT_CURRENT".into(), "QV2S0".into()), ("OT_DETAILS".into(), "QV3S0".into()), ("OT_STAGES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into()), ("OT_STEP".into(), "QV5S0 {n} {total} {name} {state}".into()), ("OT_TERMS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("OT_TITLE".into(), "QV7S0".into()), ("OT_UPCOMING".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outage_ticket().id("OT-4471").stage(1).on_stage(move |s: &u32| said.set(format!("stage {s}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outage_ticket().id("OT-4471").stage(1).on_stage(move |s: &u32| said.set(format!("stage {s}").into())))))
}

#[test]
fn outage_ticket_overrides_copy() {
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
