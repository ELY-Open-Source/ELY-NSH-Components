import { View } from "nsh";
import { PressureProfile } from "ely/energy";
import { sample } from "../samples/energy";

/** 2400 PressureProfile: pressure along the line: operating pressure against the maximum allowed by distance, and a lamp once it runs over anywhere. */
export function Demo() {
  return (
    <View class="gap-6">
      <PressureProfile posts={sample.kilometres} operating={[71, 68, 64, 60, 57, 70, 66]} allowed={[75, 75, 75, 72, 72, 72, 72]} />
      <PressureProfile posts={sample.kilometres} operating={[74, 72, 69, 66, 63, 74, 70]} allowed={[75, 75, 75, 72, 72, 72, 72]} variant="area" />
    </View>
  );
}
