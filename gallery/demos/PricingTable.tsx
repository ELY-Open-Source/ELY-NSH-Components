import { View } from "nsh";
import { PricingTable } from "ely/saas";
import { sample } from "../samples/saas";

/** 1102 PricingTable: the plans for sale side by side: monthly or yearly prices, a card per plan with what it is for, its features and a choose key, the best one tagged. */
export function Demo() {
  return (
    <View class="gap-6">
      <PricingTable plans={sample.plans} monthly={sample.plan_monthly} yearly={sample.plan_yearly} currency="USD" summaries={sample.plan_summaries} features={sample.plan_feature_lists} best={1} />
      <PricingTable plans={sample.plans} monthly={sample.plan_monthly} yearly={sample.plan_yearly} currency="USD" summaries={sample.plan_summaries} features={sample.plan_feature_lists} best={2} variant="ink" />
    </View>
  );
}
