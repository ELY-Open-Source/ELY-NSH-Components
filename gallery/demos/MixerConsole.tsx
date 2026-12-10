import { View } from "nsh";
import { MixerConsole } from "ely/audio";
import { sample } from "../samples/audio";

/** 1292 MixerConsole: the whole mix on one desk: a fader per channel and the main fader, with the channels' peak meters above. */
export function Demo() {
  return (
    <View class="gap-6">
      <MixerConsole channels={sample.mix_channels} levels={sample.mix_levels} peaks={sample.mix_peaks} />
      <MixerConsole channels={sample.mix_channels} levels={sample.mix_levels} peaks={sample.mix_peaks} variant="flush" />
    </View>
  );
}
