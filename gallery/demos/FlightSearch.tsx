import { View } from "nsh";
import { FlightSearch } from "ely/travel";
import { sample } from "../samples/travel";

/** 1786 FlightSearch: searching flights: return, one way or multi-city, the airports from and to with a swap key, the dates, travellers and cabin, and a search key. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlightSearch airports={sample.airports} dates={sample.flight_dates} />
      <FlightSearch airports={sample.airports} dates={sample.flight_dates} variant="inset" />
    </View>
  );
}
