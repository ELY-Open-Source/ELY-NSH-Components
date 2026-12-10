import { View } from "nsh";
import { DataImportWizard } from "ely/saas";
import { sample } from "../samples/saas";

/** 1131 DataImportWizard: bringing records in from a file in steps: the file dropped, each of its columns matched to a field, then a count of rows to import and the rows that will be skipped and why. */
export function Demo() {
  return (
    <View class="gap-6">
      <DataImportWizard file={sample.import_file} columns={sample.import_columns} fields={sample.import_fields} rows={1284} skipped={sample.import_skipped} />
      <DataImportWizard file="" columns={sample.import_columns} fields={sample.import_fields} rows={0} skipped={[]} variant="numbered" />
    </View>
  );
}
