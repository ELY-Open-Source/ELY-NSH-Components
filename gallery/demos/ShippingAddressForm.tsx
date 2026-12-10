import { View } from "nsh";
import { ShippingAddressForm } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0634 ShippingAddressForm: where to ship: the address in a form, a phone number for the courier, and a tick to keep it in the address book. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShippingAddressForm countries={sample.countries} value={sample.address} />
      <ShippingAddressForm countries={sample.countries} value={sample.address} error={sample.postcode_error} variant="column" />
    </View>
  );
}
