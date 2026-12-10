import { View } from "nsh";
import { ArrangementView } from "ely/audio";
import { sample } from "../samples/audio";

/** 1273 ArrangementView: a song laid out in time: section blocks on each track, a loop brace over the bars, and the transport keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArrangementView sections={sample.song_sections} tracks={sample.song_tracks} blocks={sample.song_blocks} bars={32} />
      <ArrangementView sections={sample.song_sections} tracks={sample.song_tracks} blocks={sample.song_blocks} bars={32} variant="ink" />
    </View>
  );
}
