import { View } from "nsh";
import { DigitalIdCard } from "ely/gov";
import { sample } from "../samples/gov";

/** 2421 DigitalIdCard: an electronic licence: the holder's photo and name, the licence details, a code to scan, and a key to show it full screen. */
export function Demo() {
  return (
    <View class="gap-6">
      <DigitalIdCard name="Lin Qiao" photo="asset:/gallery/assets/take1.png" kind={sample.licence} details={sample.licence_details} code="ID:440106-19900312" />
      <DigitalIdCard name="Lin Qiao" photo="asset:/gallery/assets/take1.png" kind={sample.licence} details={sample.licence_details} code="ID:440106-19900312" variant="accent" />
    </View>
  );
}
