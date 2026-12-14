//! 2109 InventoryGrid: generated from compose; renders and answers its checks.

use ely_nsh_game::{inventory_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inventory_grid().names(vec!["Rope".into(), "Torch".into()]).counts(vec![1, 3]).room(20).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn inventory_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TORCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IG_ANNOUNCE".into(), "QV0S0 {label}".into()), ("IG_CHECKED".into(), "QV1S0 {item}".into()), ("IG_COUNT".into(), "QV2S0 {n}".into()), ("IG_ORDERS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("IG_ROOM".into(), "QV4S0 {n} {max}".into()), ("IG_SORT".into(), "QV5S0".into()), ("IG_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inventory_grid().names(vec!["Rope".into(), "Torch".into()]).counts(vec![1, 3]).room(20).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inventory_grid().names(vec!["Rope".into(), "Torch".into()]).counts(vec![1, 3]).room(20).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn inventory_grid_overrides_copy() {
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
