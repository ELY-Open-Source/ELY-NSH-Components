import { View } from "nsh";
import { InsuranceCoverageCheck } from "ely/medical";
import { sample } from "../samples/medical";

/** 0911 InsuranceCoverageCheck: checking whether a medicine is covered: the medicine found by name, its tier, copay and quantity limit on a strip, and a warning when it needs prior authorisation. */
export function Demo() {
  return (
    <View class="gap-6">
      <InsuranceCoverageCheck drugs={sample.meds} tiers={sample.med_tiers} copays={sample.med_copays} limits={sample.med_limits} prior={[2]} />
      <InsuranceCoverageCheck drugs={sample.meds} tiers={sample.med_tiers} copays={sample.med_copays} limits={sample.med_limits} prior={[2]} variant="ink" />
    </View>
  );
}
