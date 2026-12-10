import { View } from "nsh";
import { FlightStatus } from "ely/travel";
import { sample } from "../samples/travel";

/** 1792 FlightStatus: where a flight stands: its number with a lamp and state word, and its milestones on a rail with the latest marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlightStatus flight={sample.status_flight} status={2} events={sample.flight_events} times={sample.flight_event_times} current={2} />
      <FlightStatus flight={sample.status_flight} status={1} events={sample.flight_events} times={sample.flight_event_times} current={1} variant="ledger" />
    </View>
  );
}
