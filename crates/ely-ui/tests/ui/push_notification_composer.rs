//! 2060 PushNotificationComposer: generated from compose; renders and answers its checks.

use ely_nsh_media::{push_notification_composer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(push_notification_composer().audiences(vec!["All".into(), "Local".into()]).reach(vec![900, 120]))))
}

#[test]
fn push_notification_composer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOCAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/120/").unwrap(), "missing {}; on screen: {:?}", "text:/120/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PN_AUDIENCE".into(), "QV0S0".into()), ("PN_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("PN_LENGTH".into(), "QV2S0 {n}".into()), ("PN_MONTHS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11".into()), ("PN_REACH".into(), "QV4S0 {n}".into()), ("PN_SCHEDULE".into(), "QV5S0".into()), ("PN_SEND".into(), "QV6S0".into()), ("PN_TEXT".into(), "QV7S0".into()), ("PN_TEXT_HINT".into(), "QV8S0".into()), ("PN_TITLE".into(), "QV9S0".into()), ("PN_TITLE_HINT".into(), "QV10S0".into()), ("PN_UNREAD".into(), "QV11S0".into()), ("PN_WEEKDAYS".into(), "QV12S0 | QV12S1 | QV12S2 | QV12S3 | QV12S4 | QV12S5 | QV12S6".into()), ("PN_WHEN".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(push_notification_composer().audiences(vec!["All".into(), "Local".into()]).reach(vec![900, 120]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(push_notification_composer().audiences(vec!["All".into(), "Local".into()]).reach(vec![900, 120]))))
}

#[test]
fn push_notification_composer_overrides_copy() {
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
