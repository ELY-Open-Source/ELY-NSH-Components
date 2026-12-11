import { View } from "nsh";
import { ViolationReview } from "ely/gov";
import { sample } from "../samples/gov";

/** 2480 ViolationReview: reviewing a traffic violation: the evidence photos, the plate, offence, place and time, a reason when rejecting, and approve or reject keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <ViolationReview case="V-55012" photos={sample.evidence_photos} facts={sample.violation_facts} />
      <ViolationReview case="V-55012" photos={sample.evidence_photos} facts={sample.violation_facts} variant="strip" />
    </View>
  );
}
