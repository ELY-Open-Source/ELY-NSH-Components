import { View } from "nsh";
import { ChopGrid } from "ely/audio";
import { sample } from "../samples/audio";

/** 1338 ChopGrid: a loop cut into slices: the slicer with its cut markers and snap mode, and a pad per slice to play it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChopGrid peaks={sample.loop_peaks} cuts={sample.loop_cuts} duration={4} />
      <ChopGrid peaks={sample.loop_peaks} cuts={sample.loop_cuts} duration={4} variant="ink" />
    </View>
  );
}
