import { View } from "nsh";
import { LearningPath } from "ely/education";
import { sample } from "../samples/education";

/** 0949 LearningPath: a track of courses toward a goal: the goal and how far along it is, then each course in order on a rail with its length, the one being taken marked, and its state when opened. */
export function Demo() {
  return (
    <View class="gap-6">
      <LearningPath goal={sample.path_goal} courses={sample.path_courses} lengths={sample.path_lengths} states={sample.path_states} current={2} />
      <LearningPath goal={sample.path_goal} courses={sample.path_courses} lengths={sample.path_lengths} states={sample.path_states} current={1} variant="ledger" />
    </View>
  );
}
