import { View } from "nsh";
import { DirectionsButton } from "ely/travel";
import { sample } from "../samples/travel";

/** 1814 DirectionsButton: the directions key: go by the mode chosen, a chevron for the other modes, and the time it takes beside it. */
export function Demo() {
  return (
    <View class="gap-6">
      <DirectionsButton eta={sample.place_eta} />
      <DirectionsButton eta={sample.place_eta} mode={2} variant="accent" />
    </View>
  );
}
