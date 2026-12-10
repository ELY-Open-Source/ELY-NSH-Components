import { View } from "nsh";
import { ScaleSelector } from "ely/audio";
import { sample } from "../samples/audio";

/** 1327 ScaleSelector: the scale notes snap to: the root, the list of scales, and the notes of the scale chosen. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScaleSelector roots={sample.root_notes} scales={sample.scale_names} steps={sample.scale_steps} />
      <ScaleSelector roots={sample.root_notes} root={9} scales={sample.scale_names} steps={sample.scale_steps} variant="quiet" />
    </View>
  );
}
