import { View } from "nsh";
import { SubscriptionPlans } from "ely/media";
import { sample } from "../samples/media";

/** 2033 SubscriptionPlans: the plans side by side: what each includes on feature rows, the recommended one tagged, a monthly or yearly switch, and a key to choose. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubscriptionPlans plans={sample.plans} features={sample.plan_features} values={sample.plan_values} best={1} />
      <SubscriptionPlans plans={sample.plans} features={sample.plan_features} values={sample.plan_values} best={2} variant="table" />
    </View>
  );
}
