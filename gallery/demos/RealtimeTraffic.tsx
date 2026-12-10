import { View } from "nsh";
import { RealtimeTraffic } from "ely/media";
import { sample } from "../samples/media";

/** 2062 RealtimeTraffic: readers on the site now: the live count with its change, readers per minute over the last half hour, and the sources they come from. */
export function Demo() {
  return (
    <View class="gap-6">
      <RealtimeTraffic now="12,480" change="+6.2%" minutes={sample.minutes} ticks={sample.minute_ticks} sources={sample.referrers} shares={[42, 27, 18, 13]} />
      <RealtimeTraffic now="3,105" change="-2.1%" minutes={sample.minutes} ticks={sample.minute_ticks} sources={sample.referrers} shares={[30, 35, 20, 15]} variant="area" />
    </View>
  );
}
