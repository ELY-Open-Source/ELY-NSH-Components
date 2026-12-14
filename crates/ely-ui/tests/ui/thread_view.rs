//! 1905 ThreadView: generated from compose; renders and answers its checks.

use ely_nsh_social::{thread_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thread_view().author("Ines").root("Kit list?").replies(vec!["Rope".into()]).authors(vec!["Theo".into()]).times(vec!["10:01".into()]).on_close(move || said.set("close".into())))))
}

#[test]
fn thread_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Close thread").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:close").unwrap(), "missing {}; on screen: {:?}", "text:said:close", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TV_CLOSE".into(), "QV0S0".into()), ("TV_COUNT".into(), "QV1S0 {n}".into()), ("TV_LABEL".into(), "QV2S0".into()), ("TV_MENTION".into(), "QV3S0 | QV3S1".into()), ("TV_REPLY".into(), "QV4S0".into()), ("TV_REPLY_HINT".into(), "QV5S0".into()), ("TV_TITLE".into(), "QV6S0".into()), ("TV_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 {n} | QV7S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thread_view().author("Ines").root("Kit list?").replies(vec!["Rope".into()]).authors(vec!["Theo".into()]).times(vec!["10:01".into()]).on_close(move || said.set("close".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thread_view().author("Ines").root("Kit list?").replies(vec!["Rope".into()]).authors(vec!["Theo".into()]).times(vec!["10:01".into()]).on_close(move || said.set("close".into())))))
}

#[test]
fn thread_view_overrides_copy() {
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
