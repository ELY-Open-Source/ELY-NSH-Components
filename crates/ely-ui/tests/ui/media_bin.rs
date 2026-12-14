//! 1425 MediaBin: generated from compose; renders and answers its checks.

use ely_nsh_video::{media_bin};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_bin().path(vec!["Harbour".into()]).bins(vec!["Day 1".into()]).clips(vec![vec!["A001.mov".into(), "2400000".into(), "2026-11-02".into(), "ProRes".into()]]).on_import(move || said.set("import".into())))))
}

#[test]
fn media_bin_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/A001.mov/i").unwrap(), "missing {}; on screen: {:?}", "text:/A001.mov/i", app.screen().texts());
    app.press("text:IMPORT MEDIA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:import").unwrap(), "missing {}; on screen: {:?}", "text:said:import", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MB_IMPORT".into(), "QV0S0".into()), ("MB_LABEL".into(), "QV1S0".into()), ("MB_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_bin().path(vec!["Harbour".into()]).bins(vec!["Day 1".into()]).clips(vec![vec!["A001.mov".into(), "2400000".into(), "2026-11-02".into(), "ProRes".into()]]).on_import(move || said.set("import".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_bin().path(vec!["Harbour".into()]).bins(vec!["Day 1".into()]).clips(vec![vec!["A001.mov".into(), "2400000".into(), "2026-11-02".into(), "ProRes".into()]]).on_import(move || said.set("import".into())))))
}

#[test]
fn media_bin_overrides_copy() {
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
