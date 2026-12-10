import { View } from "nsh";
import { MusicLibraryPicker } from "ely/video";
import { sample } from "../samples/video";

/** 1442 MusicLibraryPicker: picking music for the edit: mood chips, the tracks with their length, and a key to lay the chosen track in. */
export function Demo() {
  return (
    <View class="gap-6">
      <MusicLibraryPicker moods={sample.moods} tracks={sample.music_tracks} lengths={sample.music_lengths} />
      <MusicLibraryPicker moods={sample.moods} tracks={sample.music_tracks} lengths={sample.music_lengths} variant="blocks" />
    </View>
  );
}
