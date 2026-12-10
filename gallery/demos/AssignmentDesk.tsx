import { View } from "nsh";
import { AssignmentDesk } from "ely/media";
import { sample } from "../samples/media";

/** 2055 AssignmentDesk: the day's story ideas on a board: pitched, assigned, filing and filed columns, each card stepping along, and a key to pitch a new one. */
export function Demo() {
  return (
    <View class="gap-6">
      <AssignmentDesk stories={sample.pitches} stages={[0, 0, 1, 1, 2, 3]} />
      <AssignmentDesk stories={sample.pitches} stages={[0, 0, 1, 1, 2, 3]} variant="lanes" />
    </View>
  );
}
