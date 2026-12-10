import { View } from "nsh";
import { CurrencyConverter } from "ely/travel";
import { sample } from "../samples/travel";

/** 1830 CurrencyConverter: changing money: the amount in one currency, the currencies from and to with a swap key, the amount it makes, and the rate used. */
export function Demo() {
  return (
    <View class="gap-6">
      <CurrencyConverter currencies={sample.currencies} rates={sample.currency_rates} amount={100} />
      <CurrencyConverter currencies={sample.currencies} rates={sample.currency_rates} amount={250} variant="delta" />
    </View>
  );
}
