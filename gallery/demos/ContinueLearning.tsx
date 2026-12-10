import { View } from "nsh";
import { ContinueLearning } from "ely/education";
import { sample } from "../samples/education";

/** 0937 ContinueLearning: where the learner left off: the lesson's frame with its length, the course it belongs to, how much of it is watched, and a key that picks up from there. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContinueLearning course={sample.courses[0]} lesson={sample.lessons[2]} src={sample.photos[4]} length={sample.lesson_lengths[2]} watched={62} />
      <ContinueLearning course={sample.courses[1]} lesson={sample.lessons[1]} src={sample.photos[3]} length={sample.lesson_lengths[1]} watched={20} variant="ink" />
    </View>
  );
}
