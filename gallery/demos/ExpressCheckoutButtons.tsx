import { View } from "nsh";
import { ExpressCheckoutButtons } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0639 ExpressCheckoutButtons: one-tap wallets lined up as a key group above a rule that offers the card form instead. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExpressCheckoutButtons wallets={sample.wallets} />
      <ExpressCheckoutButtons wallets={sample.wallets} variant="primary" size="large" />
    </View>
  );
}
