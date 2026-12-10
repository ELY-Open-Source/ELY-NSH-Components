import { View } from "nsh";
import { UsageBreakdown } from "ely/saas";
import { sample } from "../samples/saas";

/** 1112 UsageBreakdown: what this period's bill is made of: a pie of each product's share and a table of the lines with their amounts; choosing a line marks its slice. */
export function Demo() {
  return (
    <View class="gap-6">
      <UsageBreakdown items={sample.bill_items} values={sample.bill_values} currency="USD" />
      <UsageBreakdown items={sample.bill_items} values={sample.bill_values} currency="USD" variant="pie" />
    </View>
  );
}
