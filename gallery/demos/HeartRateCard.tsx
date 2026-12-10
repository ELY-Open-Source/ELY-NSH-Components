import { View } from "nsh";
import { HeartRateCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0912 HeartRateCard: heart rate from a wearable: the beats per minute now against resting with its recent trace, and the minutes spent in each heart rate zone today. */
export function Demo() {
  return (
    <View class="gap-6">
      <HeartRateCard bpm={78} resting={58} recent={sample.hr_recent} zones={sample.hr_zones} />
      <HeartRateCard bpm={54} resting={58} recent={sample.hr_recent} zones={sample.hr_zones} variant="ink" />
    </View>
  );
}
