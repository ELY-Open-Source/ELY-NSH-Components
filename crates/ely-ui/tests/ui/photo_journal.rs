//! 1840 PhotoJournal: generated from compose; renders and answers its checks.

use ely_nsh_travel::{photo_journal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_journal().images(vec!["a.png".into(), "b.png".into()]))))
}

#[test]
fn photo_journal_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PHOTO JOURNAL").unwrap(), "missing {}; on screen: {:?}", "text:PHOTO JOURNAL", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PJ_CONTROLS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("PJ_COUNTER".into(), "QV1S0 {n} {total}".into()), ("PJ_PHOTOS".into(), "QV2S0".into()), ("PJ_TITLE".into(), "QV3S0".into()), ("PJ_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_journal().images(vec!["a.png".into(), "b.png".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_journal().images(vec!["a.png".into(), "b.png".into()]))))
}

#[test]
fn photo_journal_overrides_copy() {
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
