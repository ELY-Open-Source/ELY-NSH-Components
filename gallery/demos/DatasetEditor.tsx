import { View } from "nsh";
import { DatasetEditor } from "ely/ai";
import { sample } from "../samples/ai";

/** 2597 DatasetEditor: a training dataset to edit: the row count, each example's input, ideal output and split in an editable table, and a key to add a row. */
export function Demo() {
  return (
    <View class="gap-6">
      <DatasetEditor rows={sample.ds_rows} />
      <DatasetEditor rows={sample.ds_rows} variant="sheet" />
    </View>
  );
}
