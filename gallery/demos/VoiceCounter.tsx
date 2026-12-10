import { View } from "nsh";
import { VoiceCounter } from "ely/audio";
import { sample } from "../samples/audio";

/** 1329 VoiceCounter: how many voices are sounding: the count as a big figure, the share of the limit as LEDs, a warning lamp when notes are stolen, and the voice limit. */
export function Demo() {
  return (
    <View class="gap-6">
      <VoiceCounter used={12} limits={sample.voice_limits} limit={1} />
      <VoiceCounter used={32} limits={sample.voice_limits} limit={2} variant="lcd" />
    </View>
  );
}
