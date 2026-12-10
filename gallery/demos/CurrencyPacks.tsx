import { View } from "nsh";
import { CurrencyPacks } from "ely/game";
import { sample } from "../samples/game";

/** 2150 CurrencyPacks: packs of the premium currency: each with how much it holds, the bonus on top, the best value marked, and its price on a buy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CurrencyPacks amounts={[80, 400, 1200, 2600]} bonuses={[0, 20, 120, 400]} prices={sample.pack_prices} best={2} />
      <CurrencyPacks amounts={[80, 400, 1200]} bonuses={[0, 20, 120]} prices={sample.pack_prices} best={1} variant="ink" />
    </View>
  );
}
