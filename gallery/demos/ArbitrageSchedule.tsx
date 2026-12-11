import { View } from "nsh";
import { ArbitrageSchedule } from "ely/energy";
import { sample } from "../samples/energy";

/** 2347 ArbitrageSchedule: price arbitrage: the expected margin, the price each hour, and when to charge and discharge against it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArbitrageSchedule margin={1840} hours={sample.plan_hours} prices={[28, 24, 22, 31, 68, 92, 84, 55]} plan={[-1200, -1200, -1200, 0, 600, 1500, 1500, 0]} />
      <ArbitrageSchedule margin={-120} hours={sample.plan_hours} prices={[41, 40, 39, 42, 45, 47, 46, 44]} plan={[-600, 0, 0, 0, 300, 300, 0, 0]} variant="area" />
    </View>
  );
}
