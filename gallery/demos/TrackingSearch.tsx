import { View } from "nsh";
import { TrackingSearch } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0705 TrackingSearch: a tracking number looked up from a field, too short a number refused under it, and the recent numbers below to look up again. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrackingSearch recent={sample.waybills} />
      <TrackingSearch recent={sample.waybills} variant="quiet" size="large" />
    </View>
  );
}
