import { View } from "nsh";
import { UptimeBars } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1212 UptimeBars: uptime per service: a switch between the last 30, 60 and 90 days, and each service's daily uptime as bars with its average. */
export function Demo() {
  return (
    <View class="gap-6">
      <UptimeBars services={sample.services} uptime={sample.uptime_days} />
      <UptimeBars services={sample.services} uptime={sample.uptime_days} variant="line" />
    </View>
  );
}
