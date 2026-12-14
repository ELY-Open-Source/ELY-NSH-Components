//! 1903 ChannelList: generated from compose; renders and answers its checks.

use ely_nsh_social::{channel_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_list().categories(vec!["Text".into()]).channels(vec!["general".into()]).members(vec![0]).on_create(move || said.set("create".into())))))
}

#[test]
fn channel_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEW CHANNEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:create").unwrap(), "missing {}; on screen: {:?}", "text:said:create", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CN_FOLD".into(), "QV0S0 | QV0S1".into()), ("CN_LABEL".into(), "QV1S0".into()), ("CN_NEW".into(), "QV2S0".into()), ("CN_UNREAD".into(), "QV3S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_list().categories(vec!["Text".into()]).channels(vec!["general".into()]).members(vec![0]).on_create(move || said.set("create".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_list().categories(vec!["Text".into()]).channels(vec!["general".into()]).members(vec![0]).on_create(move || said.set("create".into())))))
}

#[test]
fn channel_list_overrides_copy() {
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
