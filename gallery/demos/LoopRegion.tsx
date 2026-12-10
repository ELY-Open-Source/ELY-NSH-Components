import { View } from "nsh";
import { LoopRegion } from "ely/audio";

/** 1282 LoopRegion: the loop over the song: a switch to loop, the brace to set its bars, its length, and keys to halve or double it. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoopRegion start={8} end={16} total={32} checked />
      <LoopRegion start={0} end={4} total={16} variant="ink" />
    </View>
  );
}
