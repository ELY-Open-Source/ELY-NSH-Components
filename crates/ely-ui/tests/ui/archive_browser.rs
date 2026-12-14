//! 1440 ArchiveBrowser: generated from compose; renders and answers its checks.

use ely_nsh_video::{archive_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(archive_browser().month("2026-11").projects(vec![vec!["Harbour doc".into(), "Nov 4".into(), "2.4 TB".into()]]).on_restore(move || said.set("restore".into())))))
}

#[test]
fn archive_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/harbour doc/i").unwrap(), "missing {}; on screen: {:?}", "text:/harbour doc/i", app.screen().texts());
    app.press("text:RESTORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:restore").unwrap(), "missing {}; on screen: {:?}", "text:said:restore", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AB_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("AB_CONTROLS".into(), "QV1S0 | QV1S1".into()), ("AB_EMPTY".into(), "QV2S0".into()), ("AB_MONTH".into(), "QV3S0".into()), ("AB_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("AB_RESTORE".into(), "QV5S0".into()), ("AB_TABLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(archive_browser().month("2026-11").projects(vec![vec!["Harbour doc".into(), "Nov 4".into(), "2.4 TB".into()]]).on_restore(move || said.set("restore".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(archive_browser().month("2026-11").projects(vec![vec!["Harbour doc".into(), "Nov 4".into(), "2.4 TB".into()]]).on_restore(move || said.set("restore".into())))))
}

#[test]
fn archive_browser_overrides_copy() {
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
