import { View } from "nsh";
import { FareCalendar } from "ely/travel";
import { sample } from "../samples/travel";

/** 1788 FareCalendar: when it is cheapest to fly: a month to pick the day on, the fare each day as bars under it, and the lowest fare named. */
export function Demo() {
  return (
    <View class="gap-6">
      <FareCalendar date={sample.fare_day} fares={sample.daily_fares} lowest={sample.lowest_fare} />
      <FareCalendar date={sample.fare_day} fares={sample.daily_fares} lowest={sample.lowest_fare} variant="plain" />
    </View>
  );
}
