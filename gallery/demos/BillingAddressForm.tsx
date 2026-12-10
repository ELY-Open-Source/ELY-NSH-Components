import { View } from "nsh";
import { BillingAddressForm } from "ely/saas";
import { sample } from "../samples/saas";

/** 1109 BillingAddressForm: where invoices are addressed: the company name, the address in its fields, and the email invoices go to, saved with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <BillingAddressForm countries={sample.countries} value={sample.address} />
      <BillingAddressForm countries={sample.countries} value={[]} variant="column" />
    </View>
  );
}
