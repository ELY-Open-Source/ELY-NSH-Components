import { View } from "nsh";
import { ClassAverageChart } from "ely/education";
import { sample } from "../samples/education";

/** 1035 ClassAverageChart: how classes compare over the term: each class's average across the assessments as lines, a legend that hides or shows a class, and the target average marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClassAverageChart classes={sample.class_list} assessments={sample.assessments} averages={sample.class_averages} target={75} />
      <ClassAverageChart classes={sample.class_list} assessments={sample.assessments} averages={sample.class_averages} target={75} variant="area" />
    </View>
  );
}
