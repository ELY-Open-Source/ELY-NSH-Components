import { View } from "nsh";
import { SavingsGoalCard } from "ely/banking";
import { sample } from "../samples/banking";

/** 0483 SavingsGoalCard: a savings goal: a ring of how far along, saved over target in a window, the date it is due, money added with the card's key. */
export function Demo() {
  return (
    <View class="gap-6">
      <SavingsGoalCard goal={sample.goal_name} saved={3150} target={5000} due={sample.goal_due} />
      <SavingsGoalCard goal={sample.goal_name} saved={4820} target={5000} due={sample.goal_due} variant="segments" size="large" />
    </View>
  );
}
