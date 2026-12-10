import { View } from "nsh";
import { SafetyPermit } from "ely/industry";
import { sample } from "../samples/industry";

/** 2268 SafetyPermit: a permit to work: the permit number and the work, the hazards controlled to tick, until when it holds, the issuer's signature, and a key to issue it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SafetyPermit number="PTW-1188" work="Hot work on line L-12" hazards={sample.hazard_controls} />
      <SafetyPermit number="PTW-1189" work="Tank T-204 entry" hazards={sample.hazard_controls} variant="card" />
    </View>
  );
}
