import { View } from "nsh";
import { LyricsView } from "ely/audio";
import { sample } from "../samples/audio";

/** 1370 LyricsView: a song's words in time: each line in turn, the line being sung marked, and a press on a line to jump there. */
export function Demo() {
  return (
    <View class="gap-6">
      <LyricsView lines={sample.lyrics} times={sample.lyric_times} at={9} />
      <LyricsView lines={sample.lyrics} times={sample.lyric_times} at={21} variant="native" />
    </View>
  );
}
