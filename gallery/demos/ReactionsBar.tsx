import { View } from "nsh";
import { ReactionsBar } from "ely/education";
import { sample } from "../samples/education";

/** 0960 ReactionsBar: quick feedback during a lesson: emoji reactions with their counts, the learner's own lit, and a pace switch to tell the teacher it is too slow, right or too fast. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReactionsBar counts={sample.reaction_counts} mine={[0]} pace={1} />
      <ReactionsBar counts={sample.reaction_counts} mine={[]} pace={2} variant="strip" />
    </View>
  );
}
