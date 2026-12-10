import { View } from "nsh";
import { CustomerBillingStatement } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0813 CustomerBillingStatement: a customer's statement for the month: account, period and due date, every charge line, the total due big, and a key to download it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CustomerBillingStatement customer={sample.customer} details={sample.statement_details} rows={sample.statement_rows} total={4120.5} currency="EUR" />
      <CustomerBillingStatement customer={sample.customer} details={sample.statement_details} rows={sample.statement_rows} total={4120.5} currency="EUR" variant="striped" />
    </View>
  );
}
