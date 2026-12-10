import { View } from "nsh";
import { CarShareBooking } from "ely/travel";
import { sample } from "../samples/travel";

/** 1777 CarShareBooking: booking a shared car: the cars free nearby as cards, the pickup and return dates, the price, and a key to book. */
export function Demo() {
  return (
    <View class="gap-6">
      <CarShareBooking cars={sample.share_cars} details={sample.share_car_details} dates={sample.share_dates} price={sample.share_price} />
      <CarShareBooking cars={sample.share_cars} details={sample.share_car_details} dates={sample.share_dates} price={sample.share_price} variant="masonry" />
    </View>
  );
}
