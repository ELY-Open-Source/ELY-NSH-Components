import { View } from "nsh";
import { WardRoundList } from "ely/medical";
import { sample } from "../samples/medical";

/** 0864 WardRoundList: the patients to see on a ward round, in bed order or sickest first, each ticked when seen with a line on what to look at, and how many are left. */
export function Demo() {
  return (
    <View class="gap-6">
      <WardRoundList patients={sample.round_patients} issues={sample.round_issues} acuity={[2, 4, 1, 3, 2]} />
      <WardRoundList patients={sample.round_patients} issues={sample.round_issues} acuity={[2, 4, 1, 3, 2]} variant="card" />
    </View>
  );
}
