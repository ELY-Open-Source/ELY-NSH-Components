import { View } from "nsh";
import { OnboardingChecklist } from "ely/saas";
import { sample } from "../samples/saas";

/** 1057 OnboardingChecklist: the first things to do in a new account: a cell bar of how many are done over ticked tasks with a hint each, and a key to hide the list. */
export function Demo() {
  return (
    <View class="gap-6">
      <OnboardingChecklist tasks={sample.setup_tasks} hints={sample.setup_hints} done={[0, 1]} />
      <OnboardingChecklist tasks={sample.setup_tasks} hints={sample.setup_hints} done={[0]} variant="card" />
    </View>
  );
}
