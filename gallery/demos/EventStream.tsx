import { View } from "nsh";
import { EventStream } from "ely/gov";
import { sample } from "../samples/gov";

/** 2436 EventStream: the live stream of city events: a lamp while the feed is live, and each event with its source, kind and time, filtered by kind. */
export function Demo() {
  return (
    <View class="gap-6">
      <EventStream sources={sample.event_sources} events={sample.event_lines} kinds={sample.event_kinds} times={sample.event_times} live={true} />
      <EventStream sources={sample.event_sources} events={sample.event_lines} kinds={sample.event_kinds} times={sample.event_times} live={false} variant="lines" />
    </View>
  );
}
