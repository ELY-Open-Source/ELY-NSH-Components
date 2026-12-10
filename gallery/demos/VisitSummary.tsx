import { View } from "nsh";
import { VisitSummary } from "ely/medical";
import { sample } from "../samples/medical";

/** 0821 VisitSummary: what happened at a visit: the clinician and date, the reason, diagnosis and plan set out as terms, the clinician's note folded to a few lines, and a key to download it. */
export function Demo() {
  return (
    <View class="gap-6">
      <VisitSummary clinician={sample.clinicians[0]} date={sample.visit_date} details={sample.visit_details} note={sample.visit_note} />
      <VisitSummary clinician={sample.clinicians[1]} date={sample.visit_date} details={sample.visit_details} note={sample.visit_note} variant="cells" />
    </View>
  );
}
