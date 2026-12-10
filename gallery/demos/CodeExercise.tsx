import { View } from "nsh";
import { CodeExercise } from "ely/education";
import { sample } from "../samples/education";

/** 0945 CodeExercise: a coding task: the brief, the learner's code in an editor, a key that runs the checks, their output in a console, and a lamp that lights once every check passes. */
export function Demo() {
  return (
    <View class="gap-6">
      <CodeExercise brief={sample.code_brief} filename="mean.py" value={sample.code_start} output={sample.code_output} />
      <CodeExercise brief={sample.code_brief} filename="mean.py" value={sample.code_start} output={sample.code_output} done={true} variant="bare" />
    </View>
  );
}
