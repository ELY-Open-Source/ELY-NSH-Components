//! 0609 SearchSuggestions: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{search_suggestions};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(search_suggestions().terms(vec!["desk lamp".into(), "floor lamp".into()]).departments(vec!["LIGHTING".into(), "LIGHTING".into()]).on_pick(move |t: &String| said.set(format!("pick {t}").into()))))
}

#[test]
fn search_suggestions_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FLOOR LAMP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick floor lamp").unwrap(), "missing {}; on screen: {:?}", "text:said:pick floor lamp", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_CLEAR".into(), "QV0S0".into()), ("SS_FILL".into(), "QV1S0 {term}".into()), ("SS_LABEL".into(), "QV2S0".into()), ("SS_NONE".into(), "QV3S0".into()), ("SS_PLACEHOLDER".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(search_suggestions().terms(vec!["desk lamp".into(), "floor lamp".into()]).departments(vec!["LIGHTING".into(), "LIGHTING".into()]).on_pick(move |t: &String| said.set(format!("pick {t}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(search_suggestions().terms(vec!["desk lamp".into(), "floor lamp".into()]).departments(vec!["LIGHTING".into(), "LIGHTING".into()]).on_pick(move |t: &String| said.set(format!("pick {t}").into()))))
}

#[test]
fn search_suggestions_overrides_copy() {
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
