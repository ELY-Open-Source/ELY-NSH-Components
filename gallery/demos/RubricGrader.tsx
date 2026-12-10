import { View } from "nsh";
import { RubricGrader } from "ely/education";
import { sample } from "../samples/education";

/** 0983 RubricGrader: marking against a rubric: each criterion with its levels to pick from, the total marks so far against the maximum, a comment, and a key that saves the grade once every criterion has a level. */
export function Demo() {
  return (
    <View class="gap-6">
      <RubricGrader student={sample.student} criteria={sample.rubric_criteria} levels={sample.rubric_levels} />
      <RubricGrader student={sample.student} criteria={sample.rubric_criteria} levels={sample.rubric_levels} variant="delta" />
    </View>
  );
}
