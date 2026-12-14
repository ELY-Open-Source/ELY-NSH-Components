//! 0898 PrescriptionView: generated from compose; renders and answers its checks.

use ely_nsh_medical::{prescription_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(prescription_view().rx("RX-2026-04812").details(vec!["Dr. Eva Lund".into()]).on_send(move || said.set("send".into()))))
}

#[test]
fn prescription_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Dr. Eva Lund").unwrap(), "missing {}; on screen: {:?}", "text:Dr. Eva Lund", app.screen().texts());
    app.press("text:SEND TO PHARMACY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send").unwrap(), "missing {}; on screen: {:?}", "text:said:send", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PX_CODE".into(), "QV0S0".into()), ("PX_SEND".into(), "QV1S0".into()), ("PX_TERMS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5".into()), ("PX_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(prescription_view().rx("RX-2026-04812").details(vec!["Dr. Eva Lund".into()]).on_send(move || said.set("send".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(prescription_view().rx("RX-2026-04812").details(vec!["Dr. Eva Lund".into()]).on_send(move || said.set("send".into()))))
}

#[test]
fn prescription_view_overrides_copy() {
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
