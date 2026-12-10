import { View } from "nsh";
import { CurrencyBalance } from "ely/game";
import { sample } from "../samples/game";

/** 2149 CurrencyBalance: the coin held: each currency's amount on its own readout with a key to add more. */
export function Demo() {
  return (
    <View class="gap-6">
      <CurrencyBalance names={sample.currencies} amounts={[12480, 320]} />
      <CurrencyBalance names={sample.currencies} amounts={[90, 0]} variant="frame" />
    </View>
  );
}
