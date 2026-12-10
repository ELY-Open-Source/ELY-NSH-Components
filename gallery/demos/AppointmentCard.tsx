import { View } from "nsh";
import { AppointmentCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0841 AppointmentCard: a booked appointment: the doctor and place, the time, a countdown to it, and keys to reschedule, cancel or get directions. */
export function Demo() {
  return (
    <View class="gap-6">
      <AppointmentCard doctor={sample.clinicians[0]} place={sample.clinics[0]} when={sample.next_visit} at={Date.now() + 86400000 * 2} />
      <AppointmentCard doctor={sample.clinicians[1]} place={sample.clinics[1]} when={sample.next_visit} at={Date.now() + 3600000} variant="rail" />
    </View>
  );
}
