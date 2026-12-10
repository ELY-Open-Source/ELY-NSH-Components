import { View } from "nsh";
import { ArrivalCard } from "ely/car";
import { sample } from "../samples/car";

/** 1651 ArrivalCard: you have arrived: the place, the address and walk from where the car stopped, and a key to find parking. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArrivalCard place={sample.arrival_place} details={sample.arrival_details} />
      <ArrivalCard place={sample.arrival_place} details={sample.arrival_details} variant="cells" />
    </View>
  );
}
