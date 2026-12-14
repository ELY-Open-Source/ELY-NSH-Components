//! 2152 LootboxOpen: generated from compose; renders and answers its checks.

use ely_nsh_game::{lootbox_open};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lootbox_open().item("Ashblade").rarity(4).left(2).on_open(move || said.set("open".into())))))
}

#[test]
fn lootbox_open_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN CRATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
    assert!(app.screen().matches("text:/Ashblade/i").unwrap(), "missing {}; on screen: {:?}", "text:/Ashblade/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LX_AGAIN".into(), "QV0S0".into()), ("LX_CRATE".into(), "QV1S0".into()), ("LX_LEFT".into(), "QV2S0 {n}".into()), ("LX_NO_PICTURE".into(), "QV3S0".into()), ("LX_OPEN".into(), "QV4S0".into()), ("LX_TIERS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lootbox_open().item("Ashblade").rarity(4).left(2).on_open(move || said.set("open".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lootbox_open().item("Ashblade").rarity(4).left(2).on_open(move || said.set("open".into())))))
}

#[test]
fn lootbox_open_overrides_copy() {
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
