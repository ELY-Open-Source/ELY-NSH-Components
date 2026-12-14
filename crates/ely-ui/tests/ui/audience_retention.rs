//! 2023 AudienceRetention: generated from compose; renders and answers its checks.

use ely_nsh_media::{audience_retention};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audience_retention().average("4:12").ticks(vec!["0:00".into()]).retention(vec![100.0]).usual(vec![100.0]))))
}

#[test]
fn audience_retention_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/4:12/").unwrap(), "missing {}; on screen: {:?}", "text:/4:12/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AR_AVERAGE".into(), "QV0S0 {time}".into()), ("AR_SERIES".into(), "QV1S0 | QV1S1".into()), ("AR_TITLE".into(), "QV2S0".into()), ("AR_UNIT".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audience_retention().average("4:12").ticks(vec!["0:00".into()]).retention(vec![100.0]).usual(vec![100.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audience_retention().average("4:12").ticks(vec!["0:00".into()]).retention(vec![100.0]).usual(vec![100.0]))))
}

#[test]
fn audience_retention_overrides_copy() {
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
