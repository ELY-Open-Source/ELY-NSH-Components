import { View } from "nsh";
import { TimecodeDisplay } from "ely/video";

/** 1402 TimecodeDisplay: a big timecode readout with the frame rate to pick and a key to copy the timecode. */
export function Demo() {
  return (
    <View class="gap-6">
      <TimecodeDisplay frames={86400} rate={1} />
      <TimecodeDisplay frames={4520} rate={3} variant="lcd" />
    </View>
  );
}
