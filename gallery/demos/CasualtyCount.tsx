import { View } from "nsh";
import { CasualtyCount } from "ely/gov";
import { sample } from "../samples/gov";

/** 2461 CasualtyCount: the casualty count: dead, injured, missing and rescued in counters, the time of the last update, and the count by area in bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <CasualtyCount counts={[0, 14, 3, 120]} areas={sample.districts} byArea={sample.casualties_by_area} updated="10:30" />
      <CasualtyCount counts={[2, 41, 7, 365]} areas={sample.districts} byArea={sample.casualties_by_area} updated="16:05" variant="ink" />
    </View>
  );
}
