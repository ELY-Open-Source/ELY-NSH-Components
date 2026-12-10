import { View } from "nsh";
import { UtilityBillCard } from "ely/banking";
import { sample } from "../samples/banking";

/** 0538 UtilityBillCard: a utility bill: the provider and due date on a card, use over recent months as bars, autopay switched on the card, paid with its key. */
export function Demo() {
  return (
    <View class="gap-6">
      <UtilityBillCard provider={sample.utility} due={sample.utility_due} months={sample.months} usage={[412, 388, 351, 298, 276, 304]} unit="kWh" />
      <UtilityBillCard provider={sample.utility} due={sample.utility_due} months={sample.months} usage={[412, 388, 351, 298, 276, 304]} unit="kWh" variant="ink" />
    </View>
  );
}
