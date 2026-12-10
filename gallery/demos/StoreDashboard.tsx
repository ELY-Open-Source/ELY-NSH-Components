import { View } from "nsh";
import { StoreDashboard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0684 StoreDashboard: the shop at a glance: today's readings as a strip, sales over the week as a trace, and what needs seeing to as notices that open. */
export function Demo() {
  return (
    <View class="gap-6">
      <StoreDashboard values={sample.today} sales={[3120, 2890, 3410, 4020, 3880, 5210, 4730]} days={sample.weekdays} alerts={sample.alerts} />
      <StoreDashboard values={sample.today} sales={[3120, 2890, 3410, 4020, 3880, 5210, 4730]} days={sample.weekdays} alerts={sample.alerts} variant="ink" />
    </View>
  );
}
