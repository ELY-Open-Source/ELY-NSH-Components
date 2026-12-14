//! 0618 CollectionRow: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{collection_row};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(collection_row().title("SPRING EDIT").names(vec!["LAMP".into()]).prices(vec!["$49".into()]).on_all(move || said.set("all".into()))))
}

#[test]
fn collection_row_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$49").unwrap(), "missing {}; on screen: {:?}", "text:$49", app.screen().texts());
    app.press("text:Browse full collection").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all").unwrap(), "missing {}; on screen: {:?}", "text:said:all", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_ALL".into(), "QV0S0".into()), ("CR_NO_PHOTO".into(), "QV1S0".into()), ("CR_VIEW".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(collection_row().title("SPRING EDIT").names(vec!["LAMP".into()]).prices(vec!["$49".into()]).on_all(move || said.set("all".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(collection_row().title("SPRING EDIT").names(vec!["LAMP".into()]).prices(vec!["$49".into()]).on_all(move || said.set("all".into()))))
}

#[test]
fn collection_row_overrides_copy() {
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
