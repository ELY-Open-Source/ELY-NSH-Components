import { View } from "nsh";
import { PaymentLinkGenerator } from "ely/banking";
import { sample } from "../samples/banking";

/** 0545 PaymentLinkGenerator: a link to be paid by: amount, what it is for and whether it is used once or again; the link comes out as a code to copy, share or scan. */
export function Demo() {
  return (
    <View class="gap-6">
      <PaymentLinkGenerator base={sample.pay_link} currency="USD" />
      <PaymentLinkGenerator base={sample.pay_link} currency="EUR" variant="accent" />
    </View>
  );
}
