import { View } from "nsh";
import { VcaGroup } from "ely/audio";
import { sample } from "../samples/audio";

/** 1306 VcaGroup: a VCA that rides several faders at once: its name and fader, the member tracks with their own levels, and a key to spill them out. */
export function Demo() {
  return (
    <View class="gap-6">
      <VcaGroup name={sample.group_name} members={sample.group_members} trims={sample.group_trims} level={-2} />
      <VcaGroup name={sample.group_name} members={sample.group_members} trims={sample.group_trims} level={0} variant="accent" />
    </View>
  );
}
