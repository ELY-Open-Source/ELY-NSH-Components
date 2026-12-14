//! 1159 RepoHeader: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{repo_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(repo_header().name("acme/ely").description("A ruled toolkit").counts(vec![12, 3, 4, 2]).clone("https://git.acme.dev/acme/ely.git").on_fork(move || said.set("fork".into()))))
}

#[test]
fn repo_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ACME/ELY").unwrap(), "missing {}; on screen: {:?}", "text:ACME/ELY", app.screen().texts());
    app.press("text:FORK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fork").unwrap(), "missing {}; on screen: {:?}", "text:said:fork", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RH_CLONE".into(), "QV0S0".into()), ("RH_FORK".into(), "QV1S0".into()), ("RH_STAR".into(), "QV2S0".into()), ("RH_STATS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("RH_STATS_LABEL".into(), "QV4S0".into()), ("RH_VISIBILITY".into(), "QV5S0 | QV5S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(repo_header().name("acme/ely").description("A ruled toolkit").counts(vec![12, 3, 4, 2]).clone("https://git.acme.dev/acme/ely.git").on_fork(move || said.set("fork".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(repo_header().name("acme/ely").description("A ruled toolkit").counts(vec![12, 3, 4, 2]).clone("https://git.acme.dev/acme/ely.git").on_fork(move || said.set("fork".into()))))
}

#[test]
fn repo_header_overrides_copy() {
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
