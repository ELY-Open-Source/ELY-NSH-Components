//! 1855 MessageReactions: generated from compose; renders and answers its checks.

use ely_nsh_social::{message_reactions};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(message_reactions().emojis(vec!["👍".into()]).counts(vec![3]).on_react(move |v: &String| said.set(format!("react {v}").into())))))
}

#[test]
fn message_reactions_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/3/ >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:react 👍").unwrap(), "missing {}; on screen: {:?}", "text:said:react 👍", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MR_FIND".into(), "QV0S0".into()), ("MR_GROUPS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6 | QV1S7 | QV1S8 | QV1S9".into()), ("MR_LABEL".into(), "QV2S0".into()), ("MR_PICK".into(), "QV3S0".into()), ("MR_PICK_WORDS".into(), "QV4S0 {query} | QV4S1".into()), ("MR_WORDS".into(), "QV5S0 | QV5S1 {emoji} {n} | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(message_reactions().emojis(vec!["👍".into()]).counts(vec![3]).on_react(move |v: &String| said.set(format!("react {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(message_reactions().emojis(vec!["👍".into()]).counts(vec![3]).on_react(move |v: &String| said.set(format!("react {v}").into())))))
}

#[test]
fn message_reactions_overrides_copy() {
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
