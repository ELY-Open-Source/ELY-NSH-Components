import { View } from "nsh";
import { TripLog } from "ely/car";
import { sample } from "../samples/car";

/** 1721 TripLog: past trips on a ledger, each with when it started and its distance and energy, sorted by date, distance or energy. */
export function Demo() {
  return (
    <View class="gap-6">
      <TripLog trips={sample.trips} times={sample.trip_times} details={sample.trip_details} />
      <TripLog trips={sample.trips} times={sample.trip_times} details={sample.trip_details} variant="ledger" />
    </View>
  );
}
