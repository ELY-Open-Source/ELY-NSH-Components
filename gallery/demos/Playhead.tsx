import { View } from "nsh";
import { Playhead } from "ely/video";
import { sample } from "../samples/video";

/** 1391 Playhead: the playhead's own control: its timecode, a rail with the marks, and keys to step one frame back or on. */
export function Demo() {
  return (
    <View class="gap-6">
      <Playhead at={12.5} duration={90} fps={24} marks={sample.mark_times} />
      <Playhead at={40} duration={90} fps={25} marks={sample.mark_times} variant="chapters" />
    </View>
  );
}
