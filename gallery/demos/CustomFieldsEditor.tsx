import { View } from "nsh";
import { CustomFieldsEditor } from "ely/saas";
import { sample } from "../samples/saas";

/** 1133 CustomFieldsEditor: the extra fields a record carries: the fields in an editable table of name, type and help text, and a row to add one by name and type. */
export function Demo() {
  return (
    <View class="gap-6">
      <CustomFieldsEditor names={sample.field_names} kinds={sample.field_kinds} helps={sample.field_helps} types={sample.field_types} />
      <CustomFieldsEditor names={sample.field_names} kinds={sample.field_kinds} helps={sample.field_helps} types={sample.field_types} variant="sheet" />
    </View>
  );
}
