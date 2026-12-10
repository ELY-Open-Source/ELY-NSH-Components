import { View } from "nsh";
import { TrackHeader } from "ely/audio";
import { sample } from "../samples/audio";

/** 1274 TrackHeader: the head of a track: a lamp lit while it plays, its mute, solo and record keys, and a volume knob. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrackHeader name={sample.song_tracks[0]} volume={0.8} playing />
      <TrackHeader name={sample.song_tracks[1]} volume={0.6} held={[0, 2]} variant="accent" />
    </View>
  );
}
