import { View } from "nsh";
import { CustomerProfile } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0695 CustomerProfile: one customer: their card with orders and spend, the tags the shop gave them, and what they have done as a filterable log. */
export function Demo() {
  return (
    <View class="gap-6">
      <CustomerProfile name={sample.reviewers[0]} note={sample.customer_note} values={sample.customer_figures} tags={sample.customer_tags} actions={sample.customer_actions} kinds={sample.customer_kinds} times={sample.customer_times} />
      <CustomerProfile name={sample.reviewers[0]} note={sample.customer_note} values={sample.customer_figures} tags={sample.customer_tags} actions={sample.customer_actions} kinds={sample.customer_kinds} times={sample.customer_times} variant="lines" />
    </View>
  );
}
