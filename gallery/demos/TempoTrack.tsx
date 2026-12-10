import { View } from "nsh";
import { TempoTrack } from "ely/audio";
import { sample } from "../samples/audio";

/** 1280 TempoTrack: the song's tempo over time: the tempo now with a tap key, and a line of the tempo bar by bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <TempoTrack tempos={sample.bar_tempos} tempo={124} />
      <TempoTrack tempos={sample.bar_tempos} tempo={124} connected variant="area" />
    </View>
  );
}
