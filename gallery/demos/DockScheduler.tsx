import { View } from "nsh";
import { DockScheduler } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0735 DockScheduler: dock bookings for the week on a calendar, a door picked on a menu narrowing it, and a key to book a new slot. */
export function Demo() {
  return (
    <View class="gap-6">
      <DockScheduler start="2026-12-07" bookings={sample.dock_bookings} doors={sample.doors} />
      <DockScheduler start="2026-12-07" bookings={sample.dock_bookings} doors={sample.doors} variant="day" />
    </View>
  );
}
