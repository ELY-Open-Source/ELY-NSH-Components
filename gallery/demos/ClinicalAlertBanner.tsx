import { View } from "nsh";
import { ClinicalAlertBanner } from "ely/medical";
import { sample } from "../samples/medical";

/** 0862 ClinicalAlertBanner: a clinical decision alert across the chart: what was found and why it matters at its severity, a key to review, and an override that asks once before it goes. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClinicalAlertBanner title={sample.alert_titles[0]} body={sample.alert_bodies[0]} severity={2} />
      <ClinicalAlertBanner title={sample.alert_titles[1]} body={sample.alert_bodies[1]} severity={1} variant="strip" />
    </View>
  );
}
