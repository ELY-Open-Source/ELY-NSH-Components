import { View } from "nsh";
import { AssignmentCreator } from "ely/education";
import { sample } from "../samples/education";

/** 0994 AssignmentCreator: setting new homework: the title, the instructions in a rich editor, the due date, the points, how it is handed in, whether late work is taken, and keys to assign it now or save a draft. */
export function Demo() {
  return (
    <View class="gap-6">
      <AssignmentCreator classes={sample.class_list} />
      <AssignmentCreator classes={sample.class_list} variant="floating" />
    </View>
  );
}
