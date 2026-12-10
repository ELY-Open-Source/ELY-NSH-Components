import { View } from "nsh";
import { ChapterMarkers } from "ely/media";
import { sample } from "../samples/media";

/** 1981 ChapterMarkers: a video's chapters: gaps cut in the seek rail at each chapter, and the chapters listed with their start times to jump to. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChapterMarkers at={95} length={720} starts={[0, 80, 260, 540]} names={sample.chapters} />
      <ChapterMarkers at={300} length={720} starts={[0, 80, 260, 540]} names={sample.chapters} variant="rows" />
    </View>
  );
}
