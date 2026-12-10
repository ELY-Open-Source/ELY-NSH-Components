import { View } from "nsh";
import { SaturationPanel } from "ely/audio";
import { sample } from "../samples/audio";

/** 1356 SaturationPanel: saturation: the kind of warmth as a list, the drive on a knob and as a figure, and the wave's shape once it is driven. */
export function Demo() {
  return (
    <View class="gap-6">
      <SaturationPanel kinds={sample.saturation_kinds} drive={6} samples={sample.soft_clip} />
      <SaturationPanel kinds={sample.saturation_kinds} kind={2} drive={18} samples={sample.hard_clip} variant="frame" />
    </View>
  );
}
