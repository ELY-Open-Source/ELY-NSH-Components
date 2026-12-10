import { View } from "nsh";
import { PlaybackChapters } from "ely/media";
import { sample } from "../samples/media";

/** 1998 PlaybackChapters: the chapter playing: its art large, its name and number, marks for every chapter, and keys to the chapter before and after. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlaybackChapters arts={[sample.art, sample.art, sample.art, sample.art]} names={sample.chapters} />
      <PlaybackChapters arts={[sample.art, sample.art, sample.art, sample.art]} names={sample.chapters} current={2} variant="bars" />
    </View>
  );
}
