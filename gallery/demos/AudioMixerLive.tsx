import { View } from "nsh";
import { AudioMixerLive } from "ely/video";
import { sample } from "../samples/video";

/** 1487 AudioMixerLive: the live sound: a meter per input over a fader per input and the program fader. */
export function Demo() {
  return (
    <View class="gap-6">
      <AudioMixerLive inputs={sample.live_inputs} levels={sample.live_levels} gains={sample.live_gains} />
      <AudioMixerLive inputs={sample.live_inputs} levels={sample.live_levels} gains={sample.live_gains} variant="flush" />
    </View>
  );
}
