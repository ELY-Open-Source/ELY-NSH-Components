import { View } from "nsh";
import { CivicCalendar } from "ely/gov";
import { sample } from "../samples/gov";

/** 2526 CivicCalendar: the civic calendar: a month to pick a day on, and that day's civic events with their time and place. */
export function Demo() {
  return (
    <View class="gap-6">
      <CivicCalendar day="2026-12-09" events={sample.civic_events} />
      <CivicCalendar day="2026-12-09" events={sample.civic_events} variant="plain" />
    </View>
  );
}
