import { View } from "nsh";
import { PlanPickerOnboarding } from "ely/saas";
import { sample } from "../samples/saas";

/** 1062 PlanPickerOnboarding: choosing a plan while signing up: monthly or yearly billing, the plans side by side feature by feature with one marked best, and a way to stay free. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlanPickerOnboarding plans={sample.plans} features={sample.plan_features} values={sample.plan_values} best={1} />
      <PlanPickerOnboarding plans={sample.plans} features={sample.plan_features} values={sample.plan_values} best={2} variant="columns" />
    </View>
  );
}
