import { View } from "nsh";
import { ShopKeeper } from "ely/game";
import { sample } from "../samples/game";

/** 2126 ShopKeeper: a trader: buy or sell, the goods with their price and stock, the coin held, how many to deal, and the deal key held back when the coin falls short. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShopKeeper trader={sample.traders[0]} rows={sample.goods} prices={[12, 40, 250, 6]} coin={320} />
      <ShopKeeper trader={sample.traders[1]} rows={sample.goods} prices={[12, 40, 250, 6]} coin={20} variant="ledger" />
    </View>
  );
}
