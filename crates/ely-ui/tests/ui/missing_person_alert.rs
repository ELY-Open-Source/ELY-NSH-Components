//! 2500 MissingPersonAlert: generated from compose; renders and answers its checks.

use ely_nsh_gov::{missing_person_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(missing_person_alert().name("Li Ming").facts(vec!["8".into(), "128 cm".into()]).notice("Last seen near Riverside Park at 16:00.").on_share(move || said.set("share".into())))))
}

#[test]
fn missing_person_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^128 cm$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^128 cm$/i", app.screen().texts());
    app.press("text:SHARE ALERT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MP_HELP".into(), "QV0S0".into()), ("MP_KEYS".into(), "QV1S0 | QV1S1".into()), ("MP_NO_PHOTO".into(), "QV2S0".into()), ("MP_TERMS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("MP_TITLE".into(), "QV4S0 {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(missing_person_alert().name("Li Ming").facts(vec!["8".into(), "128 cm".into()]).notice("Last seen near Riverside Park at 16:00.").on_share(move || said.set("share".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(missing_person_alert().name("Li Ming").facts(vec!["8".into(), "128 cm".into()]).notice("Last seen near Riverside Park at 16:00.").on_share(move || said.set("share".into())))))
}

#[test]
fn missing_person_alert_overrides_copy() {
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
