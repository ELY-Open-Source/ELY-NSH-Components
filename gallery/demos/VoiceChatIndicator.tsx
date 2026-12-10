import { View } from "nsh";
import { VoiceChatIndicator } from "ely/game";
import { sample } from "../samples/game";

/** 2138 VoiceChatIndicator: voice chat: who is talking now, the player's own mic with a mute key, and the push-to-talk key. */
export function Demo() {
  return (
    <View class="gap-6">
      <VoiceChatIndicator talking={sample.players.slice(0, 2)} channel={sample.voice_channels[0]} keys={["V"]} />
      <VoiceChatIndicator talking={sample.players.slice(1, 2)} channel={sample.voice_channels[1]} keys={["Caps"]} muted variant="bar" />
    </View>
  );
}
