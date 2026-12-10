import { View } from "nsh";
import { ScoreDistribution } from "ely/education";
import { sample } from "../samples/education";

/** 1036 ScoreDistribution: how a test's scores spread: how many fell in each band as a histogram, the spread by class as box plots, and the mean, median and standard deviation. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScoreDistribution bands={sample.bands} counts={[2, 5, 11, 14, 7]} classes={sample.class_list} scores={sample.class_scores} />
      <ScoreDistribution bands={sample.bands} counts={[2, 5, 11, 14, 7]} classes={sample.class_list} scores={sample.class_scores} variant="points" />
    </View>
  );
}
