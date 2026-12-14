//! 2456 AlertBroadcast: generated from compose; renders and answers its checks.

use ely_nsh_gov::{alert_broadcast};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alert_broadcast().areas(vec!["Riverside".into()]))))
}

#[test]
fn alert_broadcast_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Riverside$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Riverside$/i", app.screen().texts());
    assert!(app.screen().matches("text:Select at least one area").unwrap(), "missing {}; on screen: {:?}", "text:Select at least one area", app.screen().texts());
    app.press("text:/^Riverside$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter alert message").unwrap(), "missing {}; on screen: {:?}", "text:Enter alert message", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AB_AREAS".into(), "QV0S0".into()), ("AB_ASK".into(), "QV1S0".into()), ("AB_CHANNELS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("AB_LEVEL".into(), "QV3S0".into()), ("AB_LEVELS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("AB_NEED_AREA".into(), "QV5S0".into()), ("AB_NEED_TEXT".into(), "QV6S0".into()), ("AB_NEED_WAY".into(), "QV7S0".into()), ("AB_NO".into(), "QV8S0".into()), ("AB_SEND".into(), "QV9S0".into()), ("AB_SENT".into(), "QV10S0".into()), ("AB_TEXT".into(), "QV11S0".into()), ("AB_TEXT_HINT".into(), "QV12S0".into()), ("AB_TEXT_NOTE".into(), "QV13S0".into()), ("AB_TITLE".into(), "QV14S0".into()), ("AB_WAYS".into(), "QV15S0".into()), ("AB_YES".into(), "QV16S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alert_broadcast().areas(vec!["Riverside".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alert_broadcast().areas(vec!["Riverside".into()]))))
}

#[test]
fn alert_broadcast_overrides_copy() {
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
