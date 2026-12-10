import { View } from "nsh";
import { TakeLanes } from "ely/audio";
import { sample } from "../samples/audio";

/** 1290 TakeLanes: the takes recorded over one passage: a key per take, the chosen take's waveform, a rating for it, and a key to keep it in the comp. */
export function Demo() {
  return (
    <View class="gap-6">
      <TakeLanes takes={sample.take_names} peaks={sample.take_peaks} duration={12} chosen={1} />
      <TakeLanes takes={sample.take_names} peaks={sample.take_peaks} duration={12} variant="ink" />
    </View>
  );
}
