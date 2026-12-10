import { View } from "nsh";
import { StudyWorklist } from "ely/medical";
import { sample } from "../samples/medical";

/** 0885 StudyWorklist: a radiologist's worklist: studies by time, patient, modality, study and status, narrowed by modality chips, with how many are still unread. */
export function Demo() {
  return (
    <View class="gap-6">
      <StudyWorklist rows={sample.studies} modalities={sample.modalities} unread={4} />
      <StudyWorklist rows={sample.studies} modalities={sample.modalities} unread={0} variant="ledger" />
    </View>
  );
}
