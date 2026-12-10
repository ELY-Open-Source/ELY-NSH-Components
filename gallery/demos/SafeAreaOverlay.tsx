import { View } from "nsh";
import { SafeAreaOverlay } from "ely/video";
import { sample } from "../samples/video";

/** 1401 SafeAreaOverlay: the title safe and action safe frames over the picture, with a choice of which to show. */
export function Demo() {
  return (
    <View class="gap-6">
      <SafeAreaOverlay src={sample.still} ratio={1.78} />
      <SafeAreaOverlay src={sample.still} ratio={2.39} variant="ruler" />
    </View>
  );
}
