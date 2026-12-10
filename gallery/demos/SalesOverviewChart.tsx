import { View } from "nsh";
import { SalesOverviewChart } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0685 SalesOverviewChart: sales against the period before as two traces over a range picked on a segment, each trace hidden or shown from the legend. */
export function Demo() {
  return (
    <View class="gap-6">
      <SalesOverviewChart current={[3120, 2890, 3410, 4020, 3880, 5210, 4730]} previous={[2810, 2770, 3010, 3390, 3560, 4410, 4300]} ticks={sample.weekdays} unit="USD" />
      <SalesOverviewChart current={[3120, 2890, 3410, 4020, 3880, 5210, 4730]} previous={[2810, 2770, 3010, 3390, 3560, 4410, 4300]} ticks={sample.weekdays} unit="USD" variant="area" />
    </View>
  );
}
