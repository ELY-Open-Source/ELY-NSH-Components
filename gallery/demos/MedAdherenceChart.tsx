import { View } from "nsh";
import { MedAdherenceChart } from "ely/medical";
import { sample } from "../samples/medical";

/** 0909 MedAdherenceChart: how well medicines have been taken: each week's days shaded by the share of doses taken, the share for the period on a ring, and the streak of full days. */
export function Demo() {
  return (
    <View class="gap-6">
      <MedAdherenceChart weeks={sample.adherence_weeks} taken={sample.adherence} streak={6} />
      <MedAdherenceChart weeks={sample.adherence_weeks} taken={sample.adherence} streak={0} variant="dots" />
    </View>
  );
}
