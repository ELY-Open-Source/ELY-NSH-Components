import { View } from "nsh";
import { DiscountManager } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0696 DiscountManager: the shop's discount codes as rows: each code, how far through its use limit as a bar, a switch to turn it on or off, and a key for a new one. */
export function Demo() {
  return (
    <View class="gap-6">
      <DiscountManager codes={sample.codes} uses={[412, 38, 999]} limits={[1000, 200, 1000]} active={[0, 1]} />
      <DiscountManager codes={sample.codes} uses={[412, 38, 999]} limits={[1000, 200, 1000]} active={[0, 1]} variant="dot" />
    </View>
  );
}
