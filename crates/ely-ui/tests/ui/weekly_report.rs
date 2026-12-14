//! 1038 WeeklyReport: generated from compose; renders and answers its checks.

use ely_nsh_education::{weekly_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(weekly_report().week("8–14 Dec").values(vec!["5 h 20 m".into()]).deltas(vec!["+40 m".into()]).on_share(move || said.set("share".into()))))
}

#[test]
fn weekly_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:8–14 DEC").unwrap(), "missing {}; on screen: {:?}", "text:8–14 DEC", app.screen().texts());
    app.press("text:SHARE REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WR_BEST".into(), "QV0S0".into()), ("WR_DOWN".into(), "QV1S0 {delta}".into()), ("WR_INDEX".into(), "QV2S0".into()), ("WR_ITEMS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("WR_PERIOD".into(), "QV4S0".into()), ("WR_SHARE".into(), "QV5S0".into()), ("WR_UP".into(), "QV6S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(weekly_report().week("8–14 Dec").values(vec!["5 h 20 m".into()]).deltas(vec!["+40 m".into()]).on_share(move || said.set("share".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(weekly_report().week("8–14 Dec").values(vec!["5 h 20 m".into()]).deltas(vec!["+40 m".into()]).on_share(move || said.set("share".into()))))
}

#[test]
fn weekly_report_overrides_copy() {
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
