import { View } from "nsh";
import { VoiceMessage } from "ely/social";
import { sample } from "../samples/social";

/** 1848 VoiceMessage: a voice note: a play key, its waveform with the playhead, the length, and a speed key that steps 1x, 1.5x and 2x. */
export function Demo() {
  return (
    <View class="gap-6">
      <VoiceMessage peaks={sample.voice_peaks} duration={14} />
      <VoiceMessage peaks={sample.voice_peaks} duration={42} variant="ink" />
    </View>
  );
}
