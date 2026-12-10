import { View } from "nsh";
import { ProblemsPanel } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1257 ProblemsPanel: the problems in a workspace: counts of errors, warnings and notes, a switch to show one level, and the problems under sticky file bands with their line. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProblemsPanel files={sample.problem_files} owners={sample.problem_owners} levels={sample.problem_levels} messages={sample.problem_messages} lines={sample.problem_lines} />
      <ProblemsPanel files={sample.problem_files} owners={sample.problem_owners} levels={sample.problem_levels} messages={sample.problem_messages} lines={sample.problem_lines} variant="rule" />
    </View>
  );
}
