import { View } from "nsh";
import { LessonOutline } from "ely/education";
import { sample } from "../samples/education";

/** 0935 LessonOutline: the lessons in a module down the side: each with its length, the ones done ticked, the one in progress marked, and a ring with how much of the module is finished. */
export function Demo() {
  return (
    <View class="gap-6">
      <LessonOutline lessons={sample.lessons} lengths={sample.lesson_lengths} current={2} />
      <LessonOutline lessons={sample.lessons} lengths={sample.lesson_lengths} current={1} variant="row" />
    </View>
  );
}
