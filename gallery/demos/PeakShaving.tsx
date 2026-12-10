import { View } from "nsh";
import { PeakShaving } from "ely/industry";
import { sample } from "../samples/industry";

/** 2288 PeakShaving: peak shaving: site demand over the day against the target, a slider for the target, a lamp while the battery shaves, and the battery's charge. */
export function Demo() {
  return (
    <View class="gap-6">
      <PeakShaving ticks={sample.hours} demand={[820, 960, 1180, 1340, 1260, 980]} target={1200} charge="64" />
      <PeakShaving ticks={sample.hours} demand={[620, 700, 760, 820, 780, 690]} target={1000} charge="100" variant="area" />
    </View>
  );
}
