import { View } from "nsh";
import { LoyaltyPrograms } from "ely/travel";
import { sample } from "../samples/travel";

/** 1838 LoyaltyPrograms: the user's travel memberships with their points, how far to the next tier on a bar, and a link to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoyaltyPrograms programs={sample.programs} points={sample.program_points} tier={64} />
      <LoyaltyPrograms programs={sample.programs} points={sample.program_points} tier={20} variant="cells" />
    </View>
  );
}
