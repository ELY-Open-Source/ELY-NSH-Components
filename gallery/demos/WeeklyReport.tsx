import { View } from "nsh";
import { WeeklyReport } from "ely/education";
import { sample } from "../samples/education";

/** 1038 WeeklyReport: a learner's week in review: the week's dates, study time, lessons, quizzes and streak each with the change from last week, the study minutes by day, a line on the week's best moment, and a key to share it. */
export function Demo() {
  return (
    <View class="gap-6">
      <WeeklyReport week={sample.week_range} values={sample.week_values} deltas={sample.week_deltas} minutes={[40, 55, 0, 62, 48, 90, 25]} best={sample.week_best} />
      <WeeklyReport week={sample.week_range} values={sample.week_values} deltas={sample.week_deltas} minutes={[40, 55, 0, 62, 48, 90, 25]} best={sample.week_best} variant="ink" />
    </View>
  );
}
