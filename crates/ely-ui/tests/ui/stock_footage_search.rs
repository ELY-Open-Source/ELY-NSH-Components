//! 1441 StockFootageSearch: generated from compose; renders and answers its checks.

use ely_nsh_video::{stock_footage_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stock_footage_search().recent(vec!["storm sea".into()]).results(vec!["a.png".into()]).captions(vec!["Waves 0:14".into()]))))
}

#[test]
fn stock_footage_search_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/waves 0:14/i").unwrap(), "missing {}; on screen: {:?}", "text:/waves 0:14/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SF_CLEAR".into(), "QV0S0".into()), ("SF_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SF_PLACEHOLDER".into(), "QV2S0".into()), ("SF_RECENT".into(), "QV3S0".into()), ("SF_RESULTS".into(), "QV4S0".into()), ("SF_SCOPE".into(), "QV5S0".into()), ("SF_SCOPES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("SF_SUBMIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stock_footage_search().recent(vec!["storm sea".into()]).results(vec!["a.png".into()]).captions(vec!["Waves 0:14".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stock_footage_search().recent(vec!["storm sea".into()]).results(vec!["a.png".into()]).captions(vec!["Waves 0:14".into()]))))
}

#[test]
fn stock_footage_search_overrides_copy() {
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
