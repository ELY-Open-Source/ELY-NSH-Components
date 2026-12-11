import { View } from "nsh";
import { AppointmentGov } from "ely/gov";
import { sample } from "../samples/gov";

/** 2419 AppointmentGov: booking a visit: the office, a day on the calendar, a time slot, and a key to book once an office is picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <AppointmentGov offices={sample.offices} slots={sample.slots} day="2026-12-09" />
      <AppointmentGov offices={sample.offices} slots={sample.slots} day="2026-12-09" variant="plain" />
    </View>
  );
}
