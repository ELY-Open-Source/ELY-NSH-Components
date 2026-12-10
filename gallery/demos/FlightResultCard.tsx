import { View } from "nsh";
import { FlightResultCard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1787 FlightResultCard: one flight found: leave and land times, the airline, the airports in order, the stops on a badge, the price, and a key to pick it. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlightResultCard times={sample.flight_times} airline={sample.flight_airline} airports={sample.flight_airports} stops={1} price={sample.flight_price} />
      <FlightResultCard times={sample.flight_times} airline={sample.flight_airline} airports={sample.flight_airports} price={sample.flight_price} variant="ink" />
    </View>
  );
}
