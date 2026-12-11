import { View } from "nsh";
import { BudgetCaps } from "ely/ai";
import { sample } from "../samples/ai";

/** 2623 BudgetCaps: spend caps by team: each team's spend against its cap with a lamp once it passes it, the cap to change, and a key to save the caps. */
export function Demo() {
  return (
    <View class="gap-6">
      <BudgetCaps teams={sample.teams} used={[1840, 620, 2900, 310]} caps={[2000, 1000, 2500, 500]} />
      <BudgetCaps teams={sample.teams} used={[1840, 620, 2900, 310]} caps={[2000, 1000, 2500, 500]} variant="cells" />
    </View>
  );
}
