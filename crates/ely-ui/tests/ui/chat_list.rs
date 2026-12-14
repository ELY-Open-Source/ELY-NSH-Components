//! 1843 ChatList: generated from compose; renders and answers its checks.

use ely_nsh_social::{chat_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_list().names(vec!["Mara".into(), "Theo".into()]).previews(vec!["See you".into(), "Done".into()]).times(vec!["09:12".into(), "08:40".into()]).on_compose(move || said.set("compose".into())))))
}

#[test]
fn chat_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:New chat").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:compose").unwrap(), "missing {}; on screen: {:?}", "text:said:compose", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_LABEL".into(), "QV0S0".into()), ("CL_NEW".into(), "QV1S0".into()), ("CL_TITLE".into(), "QV2S0".into()), ("CL_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 {n} | QV3S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_list().names(vec!["Mara".into(), "Theo".into()]).previews(vec!["See you".into(), "Done".into()]).times(vec!["09:12".into(), "08:40".into()]).on_compose(move || said.set("compose".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_list().names(vec!["Mara".into(), "Theo".into()]).previews(vec!["See you".into(), "Done".into()]).times(vec!["09:12".into(), "08:40".into()]).on_compose(move || said.set("compose".into())))))
}

#[test]
fn chat_list_overrides_copy() {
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
