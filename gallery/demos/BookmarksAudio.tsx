import { View } from "nsh";
import { BookmarksAudio } from "ely/media";
import { sample } from "../samples/media";

/** 2007 BookmarksAudio: marks saved in a recording: an add key for the current moment, then each mark's time and note with a jump on press and a remove key. */
export function Demo() {
  return (
    <View class="gap-6">
      <BookmarksAudio times={[75, 410, 1322]} notes={sample.mark_notes} at={1500} />
      <BookmarksAudio times={[75, 410, 1322]} notes={sample.mark_notes} at={90} variant="ink" />
    </View>
  );
}
