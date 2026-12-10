//! 2126 ShopKeeper: generated from compose; renders and answers its checks.

use ely_game::{ShopKeeperEvent, shop_keeper};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shop_keeper().trader("Oda").rows(vec![vec!["Rope".into(), "5".into(), "9".into()]]).prices(vec![5.0]).coin(50.0).on_deal(move |e: &ShopKeeperEvent| if let ShopKeeperEvent::Deal(m, g, n) = e { said.set(format!("deal {m} {g} {n}").into()) }))))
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
