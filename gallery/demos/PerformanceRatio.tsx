import { View } from "nsh";
import { PerformanceRatio } from "ely/energy";
import { sample } from "../samples/energy";

/** 2322 PerformanceRatio: the performance ratio: today's ratio in a ring, expected and actual yield, and the ratio day by day. */
export function Demo() {
  return (
    <View class="gap-6">
      <PerformanceRatio ratio={81.4} yields={sample.pr_yields} days={sample.weekdays} history={[82.1, 80.6, 79.9, 83.0, 81.4, 78.2, 80.8]} />
      <PerformanceRatio ratio={74.2} yields={sample.pr_yields} days={sample.weekdays} history={[79.3, 77.8, 76.1, 75.4, 74.2, 73.9, 74.6]} variant="segments" />
    </View>
  );
}
