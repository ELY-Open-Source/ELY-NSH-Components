import { View } from "nsh";
import { TrendLabChart } from "ely/medical";
import { sample } from "../samples/medical";

/** 0878 TrendLabChart: lab results over time as lines, one per test, shown over three months, a year or all, with the unit on the axis. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrendLabChart tests={sample.trend_tests} dates={sample.trend_dates} values={sample.trend_values} unit="mmol/L" />
      <TrendLabChart tests={sample.trend_tests} dates={sample.trend_dates} values={sample.trend_values} unit="mmol/L" variant="area" />
    </View>
  );
}
