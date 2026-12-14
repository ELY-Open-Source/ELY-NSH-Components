//! 1481 ClientPortal: generated from compose; renders and answers its checks.

use ely_nsh_video::{client_portal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(client_portal().client("Northline TV").projects(vec!["Harbour doc".into()]).states(vec!["In review".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn client_portal_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/harbour doc/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CP_FRESH".into(), "QV0S0 {n}".into()), ("CP_MORE".into(), "QV1S0".into()), ("CP_PROJECTS".into(), "QV2S0".into()), ("CP_SUBTITLE".into(), "QV3S0".into()), ("CP_UPDATES".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(client_portal().client("Northline TV").projects(vec!["Harbour doc".into()]).states(vec!["In review".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(client_portal().client("Northline TV").projects(vec!["Harbour doc".into()]).states(vec!["In review".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn client_portal_overrides_copy() {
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
