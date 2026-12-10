import { View } from "nsh";
import { SleepTimerAudio } from "ely/media";

/** 2001 SleepTimerAudio: stopping playback later: a choice of minutes or the end of the episode, then a ring of the time left and a cancel key. */
export function Demo() {
  return (
    <View class="gap-6">
      <SleepTimerAudio />
      <SleepTimerAudio choice={3} left={0.6} minutes={18} variant="segments" />
    </View>
  );
}
