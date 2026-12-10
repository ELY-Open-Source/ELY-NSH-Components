import { View } from "nsh";
import { TaxDutyEstimate } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0645 TaxDutyEstimate: what crossing a border adds: the destination picked, the duty, tax and fee on the goods worked out as rows, and the landed total. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaxDutyEstimate countries={sample.countries} rates={sample.duty_rates} goods={420} currency="USD" />
      <TaxDutyEstimate countries={sample.countries} rates={sample.duty_rates} goods={420} currency="USD" variant="quiet" />
    </View>
  );
}
