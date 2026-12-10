import { View } from "nsh";
import { OnTimeRateChart } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0798 OnTimeRateChart: on-time delivery per carrier week by week as traces, carriers hidden or shown from the legend, with this week's overall rate on a gauge. */
export function Demo() {
  return (
    <View class="gap-6">
      <OnTimeRateChart weeks={sample.weeks.slice(0, 8)} carriers={sample.carriers} rates={sample.on_time} overall={94.6} />
      <OnTimeRateChart weeks={sample.weeks.slice(0, 8)} carriers={sample.carriers} rates={sample.on_time} overall={94.6} variant="area" />
    </View>
  );
}
