import { View } from "nsh";
import { CallParticipants } from "ely/social";
import { sample } from "../samples/social";

/** 1930 CallParticipants: who is in a call: each person with their microphone state and a mute key, then mute-all and invite keys for the host. */
export function Demo() {
  return (
    <View class="gap-6">
      <CallParticipants names={sample.people} muted={[1, 3]} />
      <CallParticipants names={sample.people} muted={[]} variant="square" />
    </View>
  );
}
