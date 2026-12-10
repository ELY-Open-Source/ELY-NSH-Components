import { View } from "nsh";
import { BillingRulesEditor } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0812 BillingRulesEditor: the rules that price a customer's logistics: each rule listed with its charge, a new one built from conditions with a rate, added with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <BillingRulesEditor rules={sample.billing_rules} charges={sample.billing_charges} fields={sample.billing_fields} />
      <BillingRulesEditor rules={sample.billing_rules} charges={sample.billing_charges} fields={sample.billing_fields} variant="index" />
    </View>
  );
}
