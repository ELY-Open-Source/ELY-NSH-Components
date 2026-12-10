import { View } from "nsh";
import { EventCard } from "ely/social";
import { sample } from "../samples/social";

/** 1909 EventCard: an event at a glance: its date stamped large, title, time and place, who is going, and keys to open it and reply. */
export function Demo() {
  return (
    <View class="gap-6">
      <EventCard title={sample.event_title} date={sample.event_date} time={sample.event_time} place={sample.place} going={sample.people} />
      <EventCard title={sample.event_title} date={sample.event_date} time={sample.event_time} place={sample.place} going={[]} variant="ink" />
    </View>
  );
}
