import { View } from "nsh";
import { PpeCheck } from "ely/industry";
import { sample } from "../samples/industry";

/** 2270 PpeCheck: the gear check at a zone's door: the zone, each piece of protective equipment to mark as worn, a lamp once all are on, and a key to enter. */
export function Demo() {
  return (
    <View class="gap-6">
      <PpeCheck zone="Paint shop" items={sample.ppe} />
      <PpeCheck zone="Foundry" items={sample.ppe} variant="ink" />
    </View>
  );
}
