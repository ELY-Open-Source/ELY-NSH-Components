import { View } from "nsh";
import { ShowNotes } from "ely/media";
import { sample } from "../samples/media";

/** 1997 ShowNotes: an episode's notes: the text folded open, the timestamps that jump the player, and the links mentioned. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShowNotes notes={sample.notes} stamps={sample.stamps} topics={sample.stamp_topics} links={sample.links} />
      <ShowNotes notes={sample.notes} stamps={sample.stamps} topics={sample.stamp_topics} links={sample.links} variant="cells" />
    </View>
  );
}
