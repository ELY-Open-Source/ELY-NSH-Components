import { View } from "nsh";
import { MusterStatus } from "ely/industry";
import { sample } from "../samples/industry";

/** 2274 MusterStatus: the muster roll call: the share accounted for on a ring, the total, safe and missing counts, and each missing person to mark found. */
export function Demo() {
  return (
    <View class="gap-6">
      <MusterStatus total={152} safe={146} missing={sample.missing_people} />
      <MusterStatus total={88} safe={88} missing={[]} variant="segments" />
    </View>
  );
}
