import { View } from "nsh";
import { TrendPanel } from "ely/saas";
import { sample } from "../samples/saas";

/** 1068 TrendPanel: a figure over time on a panel: the grain picked by day, week or month, a legend whose keys hide or show each series, and the lines or areas. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrendPanel series={sample.trend_series} values={sample.trend_values} ticks={sample.days} unit="" />
      <TrendPanel series={sample.trend_series} values={sample.trend_values} ticks={sample.days} unit="" variant="area" />
    </View>
  );
}
