import { View } from "nsh";
import { StabilizePanel } from "ely/video";

/** 1421 StabilizePanel: the stabilizer: the method, the smoothing, how far the analysis has run, and a key to analyse. */
export function Demo() {
  return (
    <View class="gap-6">
      <StabilizePanel smoothing={40} progress={72} />
      <StabilizePanel smoothing={80} progress={100} variant="segments" />
    </View>
  );
}
