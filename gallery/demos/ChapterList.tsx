import { View } from "nsh";
import { ChapterList } from "ely/media";
import { sample } from "../samples/media";

/** 2006 ChapterList: a book's chapters down a column: the heard ones done, the one playing current, each with its length, a press jumping there. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChapterList chapters={sample.chapters} lengths={sample.lengths} current={1} />
      <ChapterList chapters={sample.chapters} lengths={sample.lengths} current={2} variant="row" />
    </View>
  );
}
