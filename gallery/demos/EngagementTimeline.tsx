import { View } from "nsh";
import { EngagementTimeline } from "ely/education";
import { sample } from "../samples/education";

/** 1041 EngagementTimeline: how active learners were over a term: daily active learners as a line, the term's milestones on a rail with their dates, and the milestone chosen marked on both. */
export function Demo() {
  return (
    <View class="gap-6">
      <EngagementTimeline days={sample.term_days} active={sample.term_active} milestones={sample.milestones} dates={sample.milestone_dates} notes={sample.milestone_notes} />
      <EngagementTimeline days={sample.term_days} active={sample.term_active} milestones={sample.milestones} dates={sample.milestone_dates} notes={sample.milestone_notes} variant="line" />
    </View>
  );
}
