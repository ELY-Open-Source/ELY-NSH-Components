import { View } from "nsh";
import { OptionChain } from "ely/finance";
import { sample } from "../samples/finance";

/** 0375 OptionChain: calls and puts either side of the strike column for one expiry, in-the-money rows marked; a press picks a contract. */
export function Demo() {
  return (
    <View class="gap-6">
      <OptionChain expiries={sample.expiries} rows={sample.chain} />
      <OptionChain expiries={sample.expiries} rows={sample.chain} value={1} variant="striped" size="small" />
    </View>
  );
}
