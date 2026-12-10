import { signal, View } from "nsh";
import { PurchaseConfirm } from "ely/game";
import { Button } from "ely/ui";
import { sample } from "../samples/game";

/** 2151 PurchaseConfirm: confirming a purchase: the item with its picture, the price, the coin left after, a warning when there is not enough, and keys to buy or go back. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.purchase_open} onPress={() => open.set(true)} /> <PurchaseConfirm open={open()} item={sample.store_items[0]} picture={sample.shots[0]} price={1200} coin={2450} onConfirm={() => open.set(false)} onCancel={() => open.set(false)} /></View>);
}
