import { View } from "nsh";
import { CarRentalSearch } from "ely/travel";
import { sample } from "../samples/travel";

/** 1800 CarRentalSearch: searching rental cars: where to pick up, a switch to return it there, pickup and return date and time, the driver's age, and a key to search. */
export function Demo() {
  return (
    <View class="gap-6">
      <CarRentalSearch place={sample.rental_place} checked pickup={sample.rental_pickup} dropoff={sample.rental_dropoff} />
      <CarRentalSearch place={sample.rental_place} pickup={sample.rental_pickup} dropoff={sample.rental_dropoff} variant="rail" />
    </View>
  );
}
