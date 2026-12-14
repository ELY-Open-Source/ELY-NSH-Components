//! 2604 NodePalette: generated from compose; renders and answers its checks.

use ely_nsh_ai::{node_palette};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_palette().groups(vec!["AI".into(), "Logic".into()]).nodes(vec!["LLM".into(), "If".into()]).members(vec![0, 1]).on_add(move |i: &u32| said.set(format!("add {i}").into())))))
}

#[test]
fn node_palette_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^If$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 1").unwrap(), "missing {}; on screen: {:?}", "text:said:add 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NP_CLEAR".into(), "QV0S0".into()), ("NP_FOOTER".into(), "QV1S0".into()), ("NP_HINT".into(), "QV2S0".into()), ("NP_SEARCH".into(), "QV3S0".into()), ("NP_TITLE".into(), "QV4S0".into()), ("NP_TOGGLE".into(), "QV5S0 | QV5S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_palette().groups(vec!["AI".into(), "Logic".into()]).nodes(vec!["LLM".into(), "If".into()]).members(vec![0, 1]).on_add(move |i: &u32| said.set(format!("add {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_palette().groups(vec!["AI".into(), "Logic".into()]).nodes(vec!["LLM".into(), "If".into()]).members(vec![0, 1]).on_add(move |i: &u32| said.set(format!("add {i}").into())))))
}

#[test]
fn node_palette_overrides_copy() {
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
