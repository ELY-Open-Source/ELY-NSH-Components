import { View } from "nsh";
import { RateCompareTable } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0716 RateCompareTable: carriers' rates side by side: price, transit days and cover per carrier in columns, the best value tagged; the carrier pressed is named under the table and booked with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <RateCompareTable carriers={sample.carriers} features={sample.rate_features} values={sample.rate_values} best={sample.carriers[1]} />
      <RateCompareTable carriers={sample.carriers} features={sample.rate_features} values={sample.rate_values} best={sample.carriers[1]} variant="columns" />
    </View>
  );
}
