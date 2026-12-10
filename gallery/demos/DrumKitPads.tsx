import { View } from "nsh";
import { DrumKitPads } from "ely/audio";
import { sample } from "../samples/audio";

/** 1321 DrumKitPads: a drum kit to play by hand: the kit picker, the last hit's velocity, and a pad per drum, four to a row. */
export function Demo() {
  return (
    <View class="gap-6">
      <DrumKitPads kits={sample.kit_names} pads={sample.pad_names} />
      <DrumKitPads kits={sample.kit_names} kit={1} pads={sample.pad_names} variant="ink" />
    </View>
  );
}
