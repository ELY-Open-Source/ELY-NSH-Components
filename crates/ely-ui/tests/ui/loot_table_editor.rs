//! 2175 LootTableEditor: generated from compose; renders and answers its checks.

use ely_nsh_game::{loot_table_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loot_table_editor().rows(vec![vec!["Ore".into(), "90".into(), "1".into(), "3".into()], vec!["Gem".into(), "10".into(), "1".into(), "1".into()]]))))
}

#[test]
fn loot_table_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/10/").unwrap(), "missing {}; on screen: {:?}", "text:/10/", app.screen().texts());
    assert!(app.screen().matches("label:Drop chance").unwrap(), "missing {}; on screen: {:?}", "label:Drop chance", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LD_CHANCE".into(), "QV0S0".into()), ("LD_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("LD_EDIT".into(), "QV2S0 {cell}".into()), ("LD_INVALID".into(), "QV3S0".into()), ("LD_ROLLS".into(), "QV4S0 {n}".into()), ("LD_TITLE".into(), "QV5S0".into()), ("LD_TOTAL".into(), "QV6S0".into()), ("LD_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loot_table_editor().rows(vec![vec!["Ore".into(), "90".into(), "1".into(), "3".into()], vec!["Gem".into(), "10".into(), "1".into(), "1".into()]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loot_table_editor().rows(vec![vec!["Ore".into(), "90".into(), "1".into(), "3".into()], vec!["Gem".into(), "10".into(), "1".into(), "1".into()]]))))
}

#[test]
fn loot_table_editor_overrides_copy() {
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
