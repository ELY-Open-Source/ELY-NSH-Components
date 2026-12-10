import { View } from "nsh";
import { ParentalSpendLimit } from "ely/game";

/** 2164 ParentalSpendLimit: a guardian's spending limit: the monthly cap, what has been spent this month against it, whether each purchase needs approval, and a PIN to save the change. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParentalSpendLimit limit={25} spent={11.97} currency="EUR" required />
      <ParentalSpendLimit limit={10} spent={10} currency="USD" variant="code" />
    </View>
  );
}
