import { View } from "nsh";
import { AddressBookPicker } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0635 AddressBookPicker: the saved addresses as cards to pick one, the default marked, with keys to add another or edit the one picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <AddressBookPicker names={sample.address_names} addresses={sample.address_lines} fallback={0} />
      <AddressBookPicker names={sample.address_names} addresses={sample.address_lines} fallback={0} value={1} variant="list" />
    </View>
  );
}
