//! 0845 TelehealthRoom: generated from compose; renders and answers its checks.

use ely_nsh_medical::{telehealth_room};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(telehealth_room().names(vec!["Dr. Lund".into(), "Ingrid".into()]).on_end(move || said.set("end".into()))))
}

#[test]
fn telehealth_room_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:End call").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TR_CONTROLS".into(), "QV0S0".into()), ("TR_ELAPSED".into(), "QV1S0".into()), ("TR_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8".into()), ("TR_LABEL".into(), "QV3S0".into()), ("TR_TILES".into(), "QV4S0 {name} | QV4S1 {name} | QV4S2 | QV4S3 | QV4S4 {n}".into()), ("TR_UNITS".into(), "QV5S0 | QV5S1 {n} | QV5S2 {n} | QV5S3 {n} | QV5S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(telehealth_room().names(vec!["Dr. Lund".into(), "Ingrid".into()]).on_end(move || said.set("end".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(telehealth_room().names(vec!["Dr. Lund".into(), "Ingrid".into()]).on_end(move || said.set("end".into()))))
}

#[test]
fn telehealth_room_overrides_copy() {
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
