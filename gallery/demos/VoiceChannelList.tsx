import { View } from "nsh";
import { VoiceChannelList } from "ely/social";
import { sample } from "../samples/social";

/** 1916 VoiceChannelList: a server's voice rooms: each with who is in it, a lamp on the one you are in, and join and leave keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <VoiceChannelList rooms={sample.voice_rooms} people={sample.people} places={[0, 0, 1, 2]} current={0} />
      <VoiceChannelList rooms={sample.voice_rooms} people={sample.people} places={[1, 1, 1, 0]} current={9} variant="roster" />
    </View>
  );
}
