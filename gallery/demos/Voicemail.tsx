import { View } from "nsh";
import { Voicemail } from "ely/social";
import { sample } from "../samples/social";

/** 1935 Voicemail: voicemail: the messages left, the chosen one on a deck with its waveform, its transcript folded to three lines, and call-back and delete keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <Voicemail names={sample.people} times={sample.call_times} src={sample.audio} peaks={sample.voice_peaks} transcript={sample.transcript} />
      <Voicemail names={sample.people} times={sample.call_times} src={sample.audio} peaks={sample.voice_peaks} transcript={sample.transcript} variant="strip" />
    </View>
  );
}
