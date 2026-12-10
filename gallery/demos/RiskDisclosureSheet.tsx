import { View } from "nsh";
import { RiskDisclosureSheet } from "ely/finance";
import { sample } from "../samples/finance";

/** 0450 RiskDisclosureSheet: a risk disclosure read to the end in a scroll area, its sections headed; acknowledging unlocks only once the box is ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <RiskDisclosureSheet sections={sample.disclosure_sections} bodies={sample.disclosure_bodies} />
      <RiskDisclosureSheet sections={sample.disclosure_sections} bodies={sample.disclosure_bodies} variant="native" />
    </View>
  );
}
