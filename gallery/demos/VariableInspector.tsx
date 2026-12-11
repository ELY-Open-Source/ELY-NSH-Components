import { View } from "nsh";
import { VariableInspector } from "ely/ai";
import { sample } from "../samples/ai";

/** 2611 VariableInspector: the variables of a run: a search, and the variables grouped as inputs, step outputs and globals, each with its value to edit. */
export function Demo() {
  return (
    <View class="gap-6">
      <VariableInspector sections={sample.var_sections} counts={[2, 3, 1]} fields={sample.var_fields} values={sample.var_values} />
      <VariableInspector sections={sample.var_sections} counts={[2, 3, 1]} fields={sample.var_fields} values={sample.var_values} variant="flush" />
    </View>
  );
}
