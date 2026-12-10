import { View } from "nsh";
import { ResearchNoteCard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0436 ResearchNoteCard: an analyst's note: rating and target on badges, the thesis quoted and folded, tagged topics, the full report one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <ResearchNoteCard title={sample.note_title} byline={sample.note_byline} rating={sample.note_rating} target={sample.note_target} thesis={sample.note_thesis} topics={sample.note_topics} />
      <ResearchNoteCard title={sample.note_title} byline={sample.note_byline} rating={sample.note_rating} target={sample.note_target} thesis={sample.note_thesis} topics={sample.note_topics} variant="ink" />
    </View>
  );
}
