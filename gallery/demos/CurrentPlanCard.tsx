import { View } from "nsh";
import { CurrentPlanCard } from "ely/saas";
import { sample } from "../samples/saas";

/** 1104 CurrentPlanCard: the plan an account is on: its name and price, when it renews, what of it is in use, and keys to change or cancel it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CurrentPlanCard plan={sample.plans[1]} price={sample.plan_price} renews={sample.renew_date} items={sample.usage_items} values={sample.usage_values} />
      <CurrentPlanCard plan={sample.plans[2]} price={sample.plan_price} renews={sample.renew_date} items={sample.usage_items} values={sample.usage_values} variant="rail" />
    </View>
  );
}
