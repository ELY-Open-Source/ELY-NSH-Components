import { View } from "nsh";
import { PresetStations } from "ely/car";
import { sample } from "../samples/car";

/** 1655 PresetStations: saved stations on sixteen pads under bank keys, a press tunes to it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PresetStations stations={sample.stations} />
      <PresetStations stations={sample.stations} variant="ink" />
    </View>
  );
}
