import { View } from "nsh";
import { EventCalendar } from "ely/education";
import { sample } from "../samples/education";

/** 1019 EventCalendar: what is on at school: the month with a day to pick, chips for the kinds of event, and the events from that day on as an agenda. */
export function Demo() {
  return (
    <View class="gap-6">
      <EventCalendar events={sample.school_events} kinds={sample.event_kinds} />
      <EventCalendar events={sample.school_events} kinds={sample.event_kinds} variant="compact" />
    </View>
  );
}
