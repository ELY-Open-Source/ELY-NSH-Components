import { View } from "nsh";
import { ExamNavigator } from "ely/education";
import { sample } from "../samples/education";

/** 0979 ExamNavigator: every question in a test as numbered cells: answered, flagged and open counted on a strip, the current one marked, a flag key for it, and previous and next keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExamNavigator total={20} answered={sample.exam_answered} flagged={[4, 9]} current={6} />
      <ExamNavigator total={20} answered={sample.exam_answered} flagged={[4]} current={2} variant="compact" />
    </View>
  );
}
