import { View } from "nsh";
import { DegreeAudit } from "ely/education";
import { sample } from "../samples/education";

/** 1015 DegreeAudit: how close a student is to graduating: the share of credits done on a ring, each requirement with its credits done against needed as a bar, and the courses still to take. */
export function Demo() {
  return (
    <View class="gap-6">
      <DegreeAudit programme={sample.degree} requirements={sample.requirements} done={[48, 12, 9, 20]} needed={[60, 24, 12, 24]} remaining={sample.remaining} />
      <DegreeAudit programme={sample.degree} requirements={sample.requirements} done={[48, 12, 9, 20]} needed={[60, 24, 12, 24]} remaining={sample.remaining} variant="cells" />
    </View>
  );
}
