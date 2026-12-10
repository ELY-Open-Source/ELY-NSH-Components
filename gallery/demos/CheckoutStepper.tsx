import { View } from "nsh";
import { CheckoutStepper } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0633 CheckoutStepper: where the shopper is in checkout as stops along a line, stepped back and on with keys at either end. */
export function Demo() {
  return (
    <View class="gap-6">
      <CheckoutStepper steps={sample.checkout_steps} value={1} />
      <CheckoutStepper steps={sample.checkout_steps} value={2} variant="numbered" size="large" />
    </View>
  );
}
