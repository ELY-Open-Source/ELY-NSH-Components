import { View } from "nsh";
import { UsageByHour } from "ely/energy";
import { sample } from "../samples/energy";

/** 2376 UsageByHour: electricity by the hour: the range to show, and use each hour split into peak, shoulder and off-peak. */
export function Demo() {
  return (
    <View class="gap-6">
      <UsageByHour hours={sample.hours} usage={sample.hourly_usage} />
      <UsageByHour hours={sample.hours} usage={sample.hourly_usage} range={1} variant="grouped" />
    </View>
  );
}
