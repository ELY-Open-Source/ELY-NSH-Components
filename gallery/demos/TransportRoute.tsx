import { View } from "nsh";
import { TransportRoute } from "ely/education";
import { sample } from "../samples/education";

/** 1024 TransportRoute: a school bus route: the bus number in lit digits, the time to the student's stop, the stops in order with their times and where the bus is now, and a switch for an alert when it is near. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransportRoute bus="12" stops={sample.bus_stops} times={sample.bus_times} notes={sample.bus_notes} current={2} arrives={Date.now() + 540000} />
      <TransportRoute bus="7" stops={sample.bus_stops} times={sample.bus_times} notes={sample.bus_notes} current={0} arrives={Date.now() + 1500000} variant="ledger" />
    </View>
  );
}
