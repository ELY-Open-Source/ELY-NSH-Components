import { View } from "nsh";
import { WorkflowYamlEditor } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1195 WorkflowYamlEditor: a workflow file in YAML: the editor, a summary of what is wrong with it (tabs for indent, no trigger, no jobs) with the line, and a key to save once it is clean. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkflowYamlEditor path=".ely/ci.yml" value={sample.workflow_yaml} />
      <WorkflowYamlEditor path=".ely/ci.yml" value={sample.workflow_bad} variant="bare" />
    </View>
  );
}
