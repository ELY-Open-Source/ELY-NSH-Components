import { View } from "nsh";
import { SleepTimer } from "ely/audio";

/** 1379 SleepTimer: stopping playback after a while: the times to pick, a ring for the time left, the minutes left, and a key to cancel. */
export function Demo() {
  return (
    <View class="gap-6">
      <SleepTimer left={12} total={30} />
      <SleepTimer left={44} total={60} variant="segments" />
    </View>
  );
}
