import { View } from "nsh";
import { PracticeGenerator } from "ely/education";
import { sample } from "../samples/education";

/** 0987 PracticeGenerator: making a practice set: the topic from a menu, the difficulty, how many questions, which kinds of question, and a key that builds the set. */
export function Demo() {
  return (
    <View class="gap-6">
      <PracticeGenerator topics={sample.practice_topics} />
      <PracticeGenerator topics={sample.practice_topics} variant="bare" />
    </View>
  );
}
