import { View } from "nsh";
import { RadioChannels } from "ely/gov";
import { sample } from "../samples/gov";

/** 2503 RadioChannels: the police radio: the channels with who is on each, the signal, and a key held down to talk. */
export function Demo() {
  return (
    <View class="gap-6">
      <RadioChannels channels={sample.channels} users={sample.channel_users} value={0} signal={4} />
      <RadioChannels channels={sample.channels} users={sample.channel_users} value={1} signal={2} variant="card" />
    </View>
  );
}
