import { View } from "nsh";
import { TapCardBalance } from "ely/travel";
import { sample } from "../samples/travel";

/** 1758 TapCardBalance: the travel card's balance: the money left, a lamp when it runs low, keys to top up set amounts, and a switch to top up by itself. */
export function Demo() {
  return (
    <View class="gap-6">
      <TapCardBalance balance={23.4} card={sample.card_number} checked />
      <TapCardBalance balance={3.1} card={sample.card_number} variant="delta" />
    </View>
  );
}
