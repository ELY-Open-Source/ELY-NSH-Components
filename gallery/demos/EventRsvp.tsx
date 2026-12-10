import { View } from "nsh";
import { EventRsvp } from "ely/social";
import { sample } from "../samples/social";

/** 1910 EventRsvp: the reply to an event: going, maybe or not going, how many guests you bring, a note to the host, and the send key. */
export function Demo() {
  return (
    <View class="gap-6">
      <EventRsvp title={sample.event_title} answer={0} guests={3} />
      <EventRsvp title={sample.event_title} answer={1} guests={0} variant="bare" />
    </View>
  );
}
