import { View } from "nsh";
import { CampusMap } from "ely/education";
import { sample } from "../samples/education";

/** 1016 CampusMap: finding a place on campus: the campus plan, a search over places, chips for buildings, food, sport and services, the places that match, and the one chosen with its hours and directions. */
export function Demo() {
  return (
    <View class="gap-6">
      <CampusMap src={sample.photos[0]} places={sample.places} kinds={sample.place_kinds} notes={sample.place_notes} />
      <CampusMap src={sample.photos[0]} places={sample.places} kinds={sample.place_kinds} notes={sample.place_notes} variant="bleed" />
    </View>
  );
}
