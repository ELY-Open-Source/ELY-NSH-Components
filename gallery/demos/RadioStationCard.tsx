import { View } from "nsh";
import { RadioStationCard } from "ely/media";
import { sample } from "../samples/media";

/** 2009 RadioStationCard: a radio station: its frequency in an LCD window, the name and what is on scrolling in dot matrix, the signal bars and a power key. */
export function Demo() {
  return (
    <View class="gap-6">
      <RadioStationCard frequency="98.4" band="FM" lines={sample.station_lines} signal={3} />
      <RadioStationCard frequency="1215" band="AM" lines={sample.station_lines} signal={1} variant="paper" />
    </View>
  );
}
