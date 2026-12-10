import { View } from "nsh";
import { PlaceCard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1810 PlaceCard: a place found on the map: its photo, name, kind and distance, its stars, a lamp for open or closed, and a key for directions. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlaceCard name={sample.place_name} kind={sample.place_kind} distance={sample.place_distance} src={sample.place_photo} stars={4} open />
      <PlaceCard name={sample.place_name} kind={sample.place_kind} distance={sample.place_distance} src={sample.place_photo} stars={3} variant="ink" />
    </View>
  );
}
