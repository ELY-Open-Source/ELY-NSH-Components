import { View } from "nsh";
import { ComplianceReport } from "ely/ai";
import { sample } from "../samples/ai";

/** 2640 ComplianceReport: an AI compliance report: the share of controls passed on a ring, the controls passed, failed and in review, each control with its framework, status and evidence, and a key to export. */
export function Demo() {
  return (
    <View class="gap-6">
      <ComplianceReport rows={sample.comp_rows} figures={sample.comp_figures} score={78} />
      <ComplianceReport rows={sample.comp_rows} figures={sample.comp_figures} score={92} variant="segments" />
    </View>
  );
}
