//! 2427 PolicyQa: generated from compose; renders and answers its checks.

use ely_nsh_gov::{policy_qa};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(policy_qa().authors(vec!["You".into(), "Help desk".into()]).messages(vec!["Who qualifies?".into(), "Residents of two years.".into()]).times(vec!["09:01".into(), "09:02".into()]).me("You").suggestions(vec!["How much?".into()]).on_ask(move |q: &String| said.set(format!("ask {q}").into())))))
}

#[test]
fn policy_qa_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Residents of two years.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Residents of two years.$/i", app.screen().texts());
    app.press("text:/^How much.$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ask How much?").unwrap(), "missing {}; on screen: {:?}", "text:said:ask How much?", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PQ_ASK".into(), "QV0S0".into()), ("PQ_HINT".into(), "QV1S0".into()), ("PQ_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 {n} {max} | QV2S4".into()), ("PQ_THREAD".into(), "QV3S0".into()), ("PQ_TRY".into(), "QV4S0".into()), ("PQ_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 {n} | QV5S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(policy_qa().authors(vec!["You".into(), "Help desk".into()]).messages(vec!["Who qualifies?".into(), "Residents of two years.".into()]).times(vec!["09:01".into(), "09:02".into()]).me("You").suggestions(vec!["How much?".into()]).on_ask(move |q: &String| said.set(format!("ask {q}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(policy_qa().authors(vec!["You".into(), "Help desk".into()]).messages(vec!["Who qualifies?".into(), "Residents of two years.".into()]).times(vec!["09:01".into(), "09:02".into()]).me("You").suggestions(vec!["How much?".into()]).on_ask(move |q: &String| said.set(format!("ask {q}").into())))))
}

#[test]
fn policy_qa_overrides_copy() {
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
