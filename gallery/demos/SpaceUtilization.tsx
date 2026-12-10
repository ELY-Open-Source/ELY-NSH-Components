import { View } from "nsh";
import { SpaceUtilization } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0809 SpaceUtilization: where the building's space goes: each use as a tile sized by its square metres, and the share of storage space filled on a ring. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpaceUtilization uses={sample.space_uses} areas={[8200, 1400, 900, 600, 300]} filled={81} />
      <SpaceUtilization uses={sample.space_uses} areas={[8200, 1400, 900, 600, 300]} filled={81} variant="outline" />
    </View>
  );
}
