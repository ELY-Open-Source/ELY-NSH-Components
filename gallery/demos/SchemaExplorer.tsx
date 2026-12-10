import { View } from "nsh";
import { SchemaExplorer } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1219 SchemaExplorer: the types in a schema: the types down the side, and the chosen type's fields as a table of name, type and note. */
export function Demo() {
  return (
    <View class="gap-6">
      <SchemaExplorer types={sample.schema_types} owners={sample.field_owners} fields={sample.schema_fields} kinds={sample.schema_kinds} notes={sample.schema_notes} />
      <SchemaExplorer types={sample.schema_types} owners={sample.field_owners} fields={sample.schema_fields} kinds={sample.schema_kinds} notes={sample.schema_notes} variant="ledger" />
    </View>
  );
}
