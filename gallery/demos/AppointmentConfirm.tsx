import { View } from "nsh";
import { AppointmentConfirm } from "ely/medical";
import { sample } from "../samples/medical";

/** 0840 AppointmentConfirm: the last look before booking: doctor, time, place and reason set out, a reason line to add, a switch for a reminder, and keys to confirm or go back. */
export function Demo() {
  return (
    <View class="gap-6">
      <AppointmentConfirm details={sample.booking_details} />
      <AppointmentConfirm details={sample.booking_details} variant="cells" />
    </View>
  );
}
