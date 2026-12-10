import { View } from "nsh";
import { PayLaterOffer } from "ely/banking";
import { sample } from "../samples/banking";

/** 0535 PayLaterOffer: an offer to pay in four: four rings filling a quarter each with the date and amount under, chosen or read about. */
export function Demo() {
  return (
    <View class="gap-6">
      <PayLaterOffer amount={248} dates={sample.pay_later_dates} currency="USD" />
      <PayLaterOffer amount={248} dates={sample.pay_later_dates} currency="USD" variant="rail" />
    </View>
  );
}
