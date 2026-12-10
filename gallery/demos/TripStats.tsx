import { View } from "nsh";
import { TripStats } from "ely/travel";
import { sample } from "../samples/travel";

/** 1841 TripStats: the year in travel: countries, cities, distance and days in a strip, trips by month as bars, and distance by mode as tiles. */
export function Demo() {
  return (
    <View class="gap-6">
      <TripStats figures={sample.stat_figures} months={sample.stat_months} trips={sample.stat_trips} modes={sample.stat_modes} km={sample.stat_km} />
      <TripStats figures={sample.stat_figures} months={sample.stat_months} trips={sample.stat_trips} modes={sample.stat_modes} km={sample.stat_km} variant="outline" />
    </View>
  );
}
