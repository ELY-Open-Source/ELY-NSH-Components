import { View } from "nsh";
import { MedicalRecordList } from "ely/medical";
import { sample } from "../samples/medical";

/** 0820 MedicalRecordList: a patient's records, newest first: a search that narrows the rows as it is typed, the count found, and each row opening its record. */
export function Demo() {
  return (
    <View class="gap-6">
      <MedicalRecordList records={sample.records} />
      <MedicalRecordList records={sample.records} variant="striped" />
    </View>
  );
}
