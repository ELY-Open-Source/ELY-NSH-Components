import { View } from "nsh";
import { EventTimeline } from "ely/home";
import { sample } from "../samples/home";

/** 1542 EventTimeline: the day's security events on a line, oldest first, under the day and a count of events. */
export function Demo() {
  return (
    <View class="gap-6">
      <EventTimeline day="Today" events={sample.security_events} times={sample.security_times} details={sample.security_details} />
      <EventTimeline day="Yesterday" events={sample.security_events} times={sample.security_times} details={sample.security_details} variant="ledger" />
    </View>
  );
}
