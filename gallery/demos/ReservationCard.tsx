import { View } from "nsh";
import { ReservationCard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1827 ReservationCard: one booking: its name and state, the confirmation code with a copy key, the dates and guests, and keys to manage or cancel. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReservationCard title={sample.booking_title} code={sample.booking_code} details={sample.booking_details} />
      <ReservationCard title={sample.booking_title} code={sample.booking_code} details={sample.booking_details} status={1} variant="cells" />
    </View>
  );
}
