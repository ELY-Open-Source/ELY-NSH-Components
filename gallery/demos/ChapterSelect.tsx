import { View } from "nsh";
import { ChapterSelect } from "ely/game";
import { sample } from "../samples/game";

/** 2103 ChapterSelect: the chapters to replay as shots in a grid, the locked ones held back, the collectibles found in each, and how far the story is. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChapterSelect names={sample.chapters} shots={sample.shots} found={sample.chapter_found} unlocked={3} />
      <ChapterSelect names={sample.chapters} shots={sample.shots} found={sample.chapter_found} unlocked={5} variant="film" />
    </View>
  );
}
