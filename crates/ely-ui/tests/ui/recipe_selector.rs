//! 2203 RecipeSelector: generated from compose; renders and answers its checks.

use ely_nsh_industry::{recipe_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(recipe_selector().recipes(vec!["Lager".into(), "Stout".into()]).versions(vec!["v3".into(), "v7".into()]).terms(vec!["Mash".into()]).values(vec![vec!["65 °C".into()], vec!["68 °C".into()]]).on_load(move |i: &u32| said.set(format!("load {i}").into())))))
}

#[test]
fn recipe_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Stout$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^68 °C$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^68 °C$/i", app.screen().texts());
    app.press("text:LOAD RECIPE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:load 1").unwrap(), "missing {}; on screen: {:?}", "text:said:load 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RS_EMPTY".into(), "QV0S0".into()), ("RS_LOAD".into(), "QV1S0".into()), ("RS_PARAMETERS".into(), "QV2S0".into()), ("RS_RECIPES".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(recipe_selector().recipes(vec!["Lager".into(), "Stout".into()]).versions(vec!["v3".into(), "v7".into()]).terms(vec!["Mash".into()]).values(vec![vec!["65 °C".into()], vec!["68 °C".into()]]).on_load(move |i: &u32| said.set(format!("load {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(recipe_selector().recipes(vec!["Lager".into(), "Stout".into()]).versions(vec!["v3".into(), "v7".into()]).terms(vec!["Mash".into()]).values(vec![vec!["65 °C".into()], vec!["68 °C".into()]]).on_load(move |i: &u32| said.set(format!("load {i}").into())))))
}

#[test]
fn recipe_selector_overrides_copy() {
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
