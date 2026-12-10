import { View } from "nsh";
import { MetadataEditor } from "ely/audio";
import { sample } from "../samples/audio";

/** 1383 MetadataEditor: a track's tags as a form: title, artist, album, ISRC code, the genre, and a key to save them. */
export function Demo() {
  return (
    <View class="gap-6">
      <MetadataEditor values={sample.track_tags} genres={sample.genres} genre={2} />
      <MetadataEditor values={sample.track_tags} genres={sample.genres} invalid variant="bare" />
    </View>
  );
}
