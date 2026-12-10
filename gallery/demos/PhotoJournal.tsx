import { View } from "nsh";
import { PhotoJournal } from "ely/travel";
import { sample } from "../samples/travel";

/** 1840 PhotoJournal: the trip's photos: a numbered grid of them with their captions, each opening full screen to step through. */
export function Demo() {
  return (
    <View class="gap-6">
      <PhotoJournal images={sample.journal_photos} captions={sample.journal_captions} />
      <PhotoJournal images={sample.journal_photos} captions={sample.journal_captions} variant="strip" />
    </View>
  );
}
