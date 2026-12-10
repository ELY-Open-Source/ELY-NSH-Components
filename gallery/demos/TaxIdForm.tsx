import { View } from "nsh";
import { TaxIdForm } from "ely/saas";
import { sample } from "../samples/saas";

/** 1116 TaxIdForm: the business tax number on invoices: the country, the number in that country's format, and a tick for reverse charge when it applies. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaxIdForm countries={sample.countries} masks={sample.tax_masks} />
      <TaxIdForm countries={sample.countries} masks={sample.tax_masks} variant="bare" size="large" />
    </View>
  );
}
