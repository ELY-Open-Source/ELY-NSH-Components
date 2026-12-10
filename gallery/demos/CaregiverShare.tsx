import { View } from "nsh";
import { CaregiverShare } from "ely/medical";
import { sample } from "../samples/medical";

/** 0929 CaregiverShare: sharing health data with caregivers: who has access and their role, one picked and its access revoked after a confirm, what to share ticked, and a new caregiver invited by email. */
export function Demo() {
  return (
    <View class="gap-6">
      <CaregiverShare caregivers={sample.caregivers} roles={sample.caregiver_roles} />
      <CaregiverShare caregivers={sample.caregivers} roles={sample.caregiver_roles} variant="card" />
    </View>
  );
}
