import { View } from "nsh";
import { StoreFront } from "ely/game";
import { sample } from "../samples/game";

/** 2147 StoreFront: the in-game store: featured offers swiping across the top, the categories with how many items each holds, the items in the chosen one with their prices, and the coin held. */
export function Demo() {
  return (
    <View class="gap-6">
      <StoreFront banners={sample.shots} headlines={sample.store_lines} items={sample.store_items} prices={sample.store_prices} coin={2450} />
      <StoreFront banners={sample.shots} headlines={sample.store_lines} items={sample.store_items} prices={sample.store_prices} coin={80} variant="masonry" />
    </View>
  );
}
