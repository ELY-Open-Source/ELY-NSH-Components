import { View } from "nsh";
import { PaymentSuccessAnimation } from "ely/banking";
import { sample } from "../samples/banking";

/** 0549 PaymentSuccessAnimation: a payment gone through: a ring that sweeps full as it appears, the amount large, who was paid and when, then done. */
export function Demo() {
  return (
    <View class="gap-6">
      <PaymentSuccessAnimation amount={sample.review_amount} payee={sample.merchant} time="09:41" />
      <PaymentSuccessAnimation amount={sample.review_amount} payee={sample.merchant} time="09:41" variant="segments" size="large" />
    </View>
  );
}
