import { View } from "nsh";
import { TrackRow } from "ely/audio";
import { sample } from "../samples/audio";

/** 1374 TrackRow: one track in a list: its number, cover, title and artist, a lamp while it plays, its length, and a key to like it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrackRow index={3} cover={sample.cover} title="Night Drive" artist="Halden" duration="3:32" playing pressed />
      <TrackRow index={4} cover={sample.cover} title="Low Tide" artist="Mira Vos" duration="3:05" variant="round" />
    </View>
  );
}
