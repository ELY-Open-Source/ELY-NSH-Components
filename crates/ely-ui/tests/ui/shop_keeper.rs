//! 2126 ShopKeeper: generated from compose; renders and answers its checks.

use ely_nsh_game::{ShopKeeperEvent, shop_keeper};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shop_keeper().trader("Oda").rows(vec![vec!["Rope".into(), "5".into(), "9".into()]]).prices(vec![5.0]).coin(50.0).on_deal(move |e: &ShopKeeperEvent| { let ShopKeeperEvent::Deal(m, g, n) = e; said.set(format!("deal {m} {g} {n}").into()) }))))
}

#[test]
fn shop_keeper_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Rope").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONFIRM TRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deal 0 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:deal 0 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SO_COIN".into(), "QV0S0".into()), ("SO_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("SO_COST".into(), "QV2S0 {n}".into()), ("SO_DEAL".into(), "QV3S0".into()), ("SO_EMPTY".into(), "QV4S0".into()), ("SO_GOODS".into(), "QV5S0".into()), ("SO_MODE".into(), "QV6S0".into()), ("SO_MODES".into(), "QV7S0 | QV7S1".into()), ("SO_QTY".into(), "QV8S0".into()), ("SO_SORT".into(), "QV9S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shop_keeper().trader("Oda").rows(vec![vec!["Rope".into(), "5".into(), "9".into()]]).prices(vec![5.0]).coin(50.0).on_deal(move |e: &ShopKeeperEvent| { let ShopKeeperEvent::Deal(m, g, n) = e; said.set(format!("deal {m} {g} {n}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shop_keeper().trader("Oda").rows(vec![vec!["Rope".into(), "5".into(), "9".into()]]).prices(vec![5.0]).coin(50.0).on_deal(move |e: &ShopKeeperEvent| { let ShopKeeperEvent::Deal(m, g, n) = e; said.set(format!("deal {m} {g} {n}").into()) }))))
}

#[test]
fn shop_keeper_overrides_copy() {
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
