import { View } from "nsh";
import { MasteryHeatmap } from "ely/education";
import { sample } from "../samples/education";

/** 1026 MasteryHeatmap: how well a class has mastered each skill: students down and skills across shaded by mastery, a switch to turn the grid to skills down, and the class's weakest skill named. */
export function Demo() {
  return (
    <View class="gap-6">
      <MasteryHeatmap students={sample.class_names} skills={sample.skills} mastery={sample.mastery} />
      <MasteryHeatmap students={sample.class_names} skills={sample.skills} mastery={sample.mastery} variant="dots" />
    </View>
  );
}
