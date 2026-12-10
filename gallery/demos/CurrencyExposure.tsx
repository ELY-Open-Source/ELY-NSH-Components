import { View } from "nsh";
import { CurrencyExposure } from "ely/finance";
import { sample } from "../samples/finance";

/** 0414 CurrencyExposure: exposure by currency as bars net of hedges, the base currency's share on a ring and the hedge ratio per currency listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <CurrencyExposure currencies={sample.currencies} gross={[18, 9, 6]} hedged={[50, 0, 75]} base={0.67} />
      <CurrencyExposure currencies={sample.currencies} gross={[18, 9, 6]} hedged={[50, 0, 75]} base={0.67} variant="stacked" />
    </View>
  );
}
