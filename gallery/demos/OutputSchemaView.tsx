import { View } from "nsh";
import { OutputSchemaView } from "ely/ai";
import { sample } from "../samples/ai";

/** 2620 OutputSchemaView: what a workflow returns: a switch between the schema and an example, the JSON as a tree, and whether the last output matched. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutputSchemaView schema={sample.out_schema} example={sample.out_example} />
      <OutputSchemaView schema={sample.out_schema} example={sample.out_example} invalid variant="text" />
    </View>
  );
}
