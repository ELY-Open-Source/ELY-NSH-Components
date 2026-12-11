import { View } from "nsh";
import { ToolSchemaEditor } from "ely/ai";
import { sample } from "../samples/ai";

/** 2566 ToolSchemaEditor: a tool's input schema: the JSON in an editor, the errors found in it each linked to its field, and a key to save it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ToolSchemaEditor value={sample.schema_json} />
      <ToolSchemaEditor value={sample.schema_json_bad} errors={sample.schema_errors} fields={sample.schema_fields} variant="bare" />
    </View>
  );
}
