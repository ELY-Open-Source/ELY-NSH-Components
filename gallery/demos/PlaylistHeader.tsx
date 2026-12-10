import { View } from "nsh";
import { PlaylistHeader } from "ely/audio";
import { sample } from "../samples/audio";

/** 1375 PlaylistHeader: the top of a playlist: the cover, the name, who made it and what it is for, its track count, length and saves, and keys to play or shuffle. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlaylistHeader cover={sample.cover} name="Late Shift" about={sample.playlist_about} facts={sample.playlist_facts} />
      <PlaylistHeader cover={sample.cover} name="Sunday Slow" about={sample.playlist_about} facts={sample.playlist_facts} variant="plate" />
    </View>
  );
}
