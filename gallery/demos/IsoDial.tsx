import { View } from "nsh";
import { IsoDial } from "ely/video";
import { sample } from "../samples/video";

/** 1447 IsoDial: the ISO dial clicking through the sensitivities, with a chip for auto ISO. */
export function Demo() {
  return (
    <View class="gap-6">
      <IsoDial steps={sample.iso_steps} value={3} />
      <IsoDial steps={sample.iso_steps} value={6} variant="inverse" />
    </View>
  );
}
