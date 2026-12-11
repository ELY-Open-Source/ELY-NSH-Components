import { View } from "nsh";
import { StreetlightStatus } from "ely/gov";
import { sample } from "../samples/gov";

/** 2511 StreetlightStatus: the streetlights: how many are on, off and faulty, the faulty lights with their street and fault, and a key to order a repair. */
export function Demo() {
  return (
    <View class="gap-6">
      <StreetlightStatus counts={[4210, 380, 27]} faults={sample.light_faults} />
      <StreetlightStatus counts={[4210, 380, 27]} faults={sample.light_faults} variant="donut" />
    </View>
  );
}
