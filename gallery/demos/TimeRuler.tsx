import { View } from "nsh";
import { TimeRuler } from "ely/audio";

/** 1279 TimeRuler: the song's time ruler: a rail to move the playhead, the position as a big readout in bars or in minutes, and a key to switch. */
export function Demo() {
  return (
    <View class="gap-6">
      <TimeRuler at={42} duration={210} tempo={124} />
      <TimeRuler at={42} duration={210} tempo={124} variant="lcd" />
    </View>
  );
}
