import { View } from "nsh";
import { ParkingFinder } from "ely/car";
import { sample } from "../samples/car";

/** 1645 ParkingFinder: car parks near the destination in a table of distance, free spaces and price, filtered by kind. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParkingFinder rows={sample.parking_rows} counts={sample.parking_counts} filter={0} />
      <ParkingFinder rows={sample.parking_rows} counts={sample.parking_counts} filter={1} variant="ledger" />
    </View>
  );
}
