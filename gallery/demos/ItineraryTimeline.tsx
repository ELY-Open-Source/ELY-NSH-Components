import { View } from "nsh";
import { ItineraryTimeline } from "ely/travel";
import { sample } from "../samples/travel";

/** 1824 ItineraryTimeline: the trip day by day: each day's plans under its date plate, today tagged, and a key to add a plan. */
export function Demo() {
  return (
    <View class="gap-6">
      <ItineraryTimeline events={sample.itinerary} />
      <ItineraryTimeline events={sample.itinerary} variant="compact" />
    </View>
  );
}
