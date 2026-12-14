//! 2264 AlarmPriorityBadge: generated from compose; renders and answers its checks.

use ely_nsh_industry::{alarm_priority_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_priority_badge().priority(1).count(4).lit(true))))
}

#[test]
fn alarm_priority_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Respond within 10 minutes.").unwrap(), "missing {}; on screen: {:?}", "text:Respond within 10 minutes.", app.screen().texts());
    assert!(app.screen().matches("label:/High Unacknowledged/").unwrap(), "missing {}; on screen: {:?}", "label:/High Unacknowledged/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AP_ACKED".into(), "QV0S0".into()), ("AP_ANNOUNCE".into(), "QV1S0".into()), ("AP_NAMES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("AP_RESPONSES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("AP_UNACKED".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_priority_badge().priority(1).count(4).lit(true))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_priority_badge().priority(1).count(4).lit(true))))
}

#[test]
fn alarm_priority_badge_overrides_copy() {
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
