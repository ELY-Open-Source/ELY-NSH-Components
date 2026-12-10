import { View } from "nsh";
import { ContentFilter } from "ely/social";
import { sample } from "../samples/social";

/** 1946 ContentFilter: what to keep out of view: muted words as tags, topics to hide as chips, and how strict the filter is in steps. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContentFilter words={sample.muted_words} topics={sample.filter_topics} strict={1} />
      <ContentFilter words={[]} topics={sample.filter_topics} strict={2} variant="accent" />
    </View>
  );
}
