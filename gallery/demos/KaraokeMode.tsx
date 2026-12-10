import { View } from "nsh";
import { KaraokeMode } from "ely/car";
import { sample } from "../samples/car";

/** 1664 KaraokeMode: karaoke: the lyric at the playhead, the microphone levels, and the echo to dial in. */
export function Demo() {
  return (
    <View class="gap-6">
      <KaraokeMode lyrics={sample.lyrics} times={sample.lyric_times} at={6} mics={[-12, -30]} echo={0.3} />
      <KaraokeMode lyrics={sample.lyrics} times={sample.lyric_times} at={6} mics={[-8, -14]} echo={0.6} variant="transcript" />
    </View>
  );
}
