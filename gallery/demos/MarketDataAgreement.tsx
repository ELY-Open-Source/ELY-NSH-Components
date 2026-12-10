import { View } from "nsh";
import { MarketDataAgreement } from "ely/finance";
import { sample } from "../samples/finance";

/** 0469 MarketDataAgreement: the exchange data agreement: professional status declared, the terms accepted with the required ones gating it. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarketDataAgreement terms={sample.data_terms} />
      <MarketDataAgreement terms={sample.data_terms} variant="ink" />
    </View>
  );
}
