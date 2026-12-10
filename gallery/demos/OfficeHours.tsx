import { View } from "nsh";
import { OfficeHours } from "ely/education";
import { sample } from "../samples/education";

/** 1004 OfficeHours: a teacher's open hours: the week with the slots and who booked them, a switch to take bookings, and the meeting link with a key to copy it. */
export function Demo() {
  return (
    <View class="gap-6">
      <OfficeHours start="2026-12-14" slots={sample.office_slots} link={sample.office_link} open={true} />
      <OfficeHours start="2026-12-14" slots={sample.office_slots} link={sample.office_link} open={false} variant="day" />
    </View>
  );
}
