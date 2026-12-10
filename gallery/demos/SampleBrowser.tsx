import { View } from "nsh";
import { SampleBrowser } from "ely/audio";
import { sample } from "../samples/audio";

/** 1343 SampleBrowser: samples on disk to audition: the list of samples with their length, the chosen sample's wave, and keys to play it or use it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SampleBrowser names={sample.sample_names} lengths={sample.sample_lengths} peaks={sample.sample_peaks} />
      <SampleBrowser names={sample.sample_names} lengths={sample.sample_lengths} peaks={sample.sample_peaks} variant="index" />
    </View>
  );
}
