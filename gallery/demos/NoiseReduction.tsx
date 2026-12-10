import { View } from "nsh";
import { NoiseReduction } from "ely/video";
import { sample } from "../samples/video";

/** 1422 NoiseReduction: the denoiser: one ring for luma and its cap for chroma, the frames to look across, motion estimation, and the picture before and after. */
export function Demo() {
  return (
    <View class="gap-6">
      <NoiseReduction luma={0.35} chroma={0.6} before={sample.still_noisy} after={sample.still} />
      <NoiseReduction luma={0.7} chroma={0.3} before={sample.still_noisy} after={sample.still} variant="inverse" />
    </View>
  );
}
