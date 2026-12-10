import { View } from "nsh";
import { DowngradeFlow } from "ely/saas";
import { sample } from "../samples/saas";

/** 1106 DowngradeFlow: moving to a smaller plan in steps: the plan to move to, what will stop working, then a tick to accept before it takes effect at the period's end. */
export function Demo() {
  return (
    <View class="gap-6">
      <DowngradeFlow plans={sample.lower_plans} losses={sample.plan_losses} ends={sample.renew_date} />
      <DowngradeFlow plans={sample.lower_plans} losses={sample.plan_losses} ends={sample.renew_date} variant="numbered" />
    </View>
  );
}
