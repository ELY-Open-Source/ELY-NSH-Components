import { View } from "nsh";
import { AssignmentSubmit } from "ely/education";
import { sample } from "../samples/education";

/** 0970 AssignmentSubmit: handing work in: the assignment, a drop area for files, the files added with their sizes, a note to the teacher, a pledge that the work is one's own, and a key that hands it in once the pledge is ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <AssignmentSubmit title={sample.assignments[0]} files={sample.submit_files} sizes={sample.submit_sizes} />
      <AssignmentSubmit title={sample.assignments[1]} files={[]} sizes={[]} variant="strip" />
    </View>
  );
}
