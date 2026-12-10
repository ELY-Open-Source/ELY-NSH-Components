import { View } from "nsh";
import { VariablesInspector } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1264 VariablesInspector: the variables in the paused frame: the frame's name, and the locals and globals as sections of name and value, each value editable in place. */
export function Demo() {
  return (
    <View class="gap-6">
      <VariablesInspector frame={sample.debug_frame} sections={sample.var_scopes} counts={sample.var_counts} names={sample.var_names} values={sample.var_values} />
      <VariablesInspector frame={sample.debug_frame} sections={sample.var_scopes} counts={sample.var_counts} names={sample.var_names} values={sample.var_values} variant="flush" />
    </View>
  );
}
