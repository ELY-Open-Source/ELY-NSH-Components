import { View } from "nsh";
import { StandardsAlignment } from "ely/education";
import { sample } from "../samples/education";

/** 1001 StandardsAlignment: which standards a unit's lessons cover: lessons down, standards across, how strongly each lesson teaches each standard as a heat grid, and the standards no lesson covers yet. */
export function Demo() {
  return (
    <View class="gap-6">
      <StandardsAlignment lessons={sample.unit_lessons} standards={sample.standards} coverage={sample.coverage} />
      <StandardsAlignment lessons={sample.unit_lessons} standards={sample.standards} coverage={sample.coverage} variant="dots" />
    </View>
  );
}
