import { View } from "nsh";
import { TimeZoneClock } from "ely/travel";
import { sample } from "../samples/travel";

/** 1833 TimeZoneClock: home and away: two running clocks, the zone where the trip goes picked from a list, and the hours between them. */
export function Demo() {
  return (
    <View class="gap-6">
      <TimeZoneClock times={sample.clock_times} zones={sample.time_zones} zone={sample.trip_zone} />
      <TimeZoneClock times={sample.clock_times} zones={sample.time_zones} zone={sample.trip_zone} variant="lcd" />
    </View>
  );
}
