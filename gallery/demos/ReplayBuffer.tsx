import { View } from "nsh";
import { ReplayBuffer } from "ely/video";

/** 1493 ReplayBuffer: the replay buffer: a switch to keep the last moments, a lamp while it records, how many seconds it keeps, and a key to save a replay. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReplayBuffer checked seconds={30} />
      <ReplayBuffer seconds={120} variant="bar" />
    </View>
  );
}
