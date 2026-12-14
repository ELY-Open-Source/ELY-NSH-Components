//! 1000 ResourceLibrary: generated from compose; renders and answers its checks.

use ely_nsh_education::{resource_library};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(resource_library().path(vec!["Science".into()]).folders(vec!["Year 7".into()]).rows(vec![vec!["cells.pdf".into(), "48000".into(), "2026-11-02".into(), "PDF".into()]]).on_upload(move || said.set("upload".into()))))
}

#[test]
fn resource_library_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CELLS.PDF").unwrap(), "missing {}; on screen: {:?}", "text:CELLS.PDF", app.screen().texts());
    app.press("text:UPLOAD FILE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upload").unwrap(), "missing {}; on screen: {:?}", "text:said:upload", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RL_LABEL".into(), "QV0S0".into()), ("RL_TITLE".into(), "QV1S0".into()), ("RL_UPLOAD".into(), "QV2S0".into()), ("RL_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(resource_library().path(vec!["Science".into()]).folders(vec!["Year 7".into()]).rows(vec![vec!["cells.pdf".into(), "48000".into(), "2026-11-02".into(), "PDF".into()]]).on_upload(move || said.set("upload".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(resource_library().path(vec!["Science".into()]).folders(vec!["Year 7".into()]).rows(vec![vec!["cells.pdf".into(), "48000".into(), "2026-11-02".into(), "PDF".into()]]).on_upload(move || said.set("upload".into()))))
}

#[test]
fn resource_library_overrides_copy() {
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
