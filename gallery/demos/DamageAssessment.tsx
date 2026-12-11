import { View } from "nsh";
import { DamageAssessment } from "ely/gov";

/** 2469 DamageAssessment: assessing damage to a building: before and after pictures with a divider to compare, the damage grade, notes, and a key to record it. */
export function Demo() {
  return (
    <View class="gap-6">
      <DamageAssessment address="12 Mill Lane" before="asset:/gallery/assets/take1.png" after="asset:/gallery/assets/take2.png" />
      <DamageAssessment address="12 Mill Lane" before="asset:/gallery/assets/take1.png" after="asset:/gallery/assets/take2.png" variant="fade" />
    </View>
  );
}
