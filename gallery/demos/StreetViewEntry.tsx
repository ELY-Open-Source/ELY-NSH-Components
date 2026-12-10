import { View } from "nsh";
import { StreetViewEntry } from "ely/travel";
import { sample } from "../samples/travel";

/** 1818 StreetViewEntry: a way into street view: a picture of the street with its address, a tag for street view, and a key to step in. */
export function Demo() {
  return (
    <View class="gap-6">
      <StreetViewEntry src={sample.street_picture} place={sample.street_place} />
      <StreetViewEntry src={sample.street_picture} place={sample.street_place} variant="frame" />
    </View>
  );
}
