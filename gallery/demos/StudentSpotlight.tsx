import { View } from "nsh";
import { StudentSpotlight } from "ely/education";
import { sample } from "../samples/education";

/** 0967 StudentSpotlight: one student's good work shown to the class: the student with their figures, the piece of work, a line from it quoted, and the class's reactions. */
export function Demo() {
  return (
    <View class="gap-6">
      <StudentSpotlight name={sample.spot_name} note={sample.spot_note} values={sample.spot_values} work={sample.photos[1]} quote={sample.spot_quote} counts={sample.reaction_counts} />
      <StudentSpotlight name={sample.spot_name} note={sample.spot_note} values={sample.spot_values} work={sample.photos[1]} quote={sample.spot_quote} counts={sample.reaction_counts} variant="hover" />
    </View>
  );
}
