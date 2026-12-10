import { View } from "nsh";
import { LockerMap } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0788 LockerMap: parcel lockers nearby plotted around you, each with its free compartments and distance to pick from, chosen with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LockerMap lockers={sample.lockers} free={sample.locker_free} places={sample.locker_places} />
      <LockerMap lockers={sample.lockers} free={sample.locker_free} places={sample.locker_places} variant="bubble" />
    </View>
  );
}
