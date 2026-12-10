import { View } from "nsh";
import { ServiceBooking } from "ely/car";
import { sample } from "../samples/car";

/** 1716 ServiceBooking: booking a service: the centre, the day, the work to do, and a key to book that spins while it sends. */
export function Demo() {
  return (
    <View class="gap-6">
      <ServiceBooking centres={sample.centres} date="2026-05-14" />
      <ServiceBooking centres={sample.centres} date="2026-05-20" loading variant="card" />
    </View>
  );
}
