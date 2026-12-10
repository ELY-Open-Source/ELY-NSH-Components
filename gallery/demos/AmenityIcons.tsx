import { View } from "nsh";
import { AmenityIcons } from "ely/travel";
import { sample } from "../samples/travel";

/** 1796 AmenityIcons: what a place has: each amenity with a glyph, lit if it has it and muted if not, in a grid or a list. */
export function Demo() {
  return (
    <View class="gap-6">
      <AmenityIcons amenities={sample.amenities} available={[0, 1, 2, 4, 6]} />
      <AmenityIcons amenities={sample.amenities} available={[0, 3]} variant="list" />
    </View>
  );
}
