import { View } from "nsh";
import { TripCard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1825 TripCard: one trip at a glance: a picture of the place, its name and dates, the time until it starts, and who is going. */
export function Demo() {
  return (
    <View class="gap-6">
      <TripCard src={sample.trip_picture} place={sample.trip_place} dates={sample.trip_dates} starts={sample.trip_starts} people={sample.trip_people} />
      <TripCard src={sample.trip_picture} place={sample.trip_place} dates={sample.trip_dates} starts={sample.trip_starts} people={sample.trip_people} variant="bleed" />
    </View>
  );
}
