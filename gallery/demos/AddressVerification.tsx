import { View } from "nsh";
import { AddressVerification } from "ely/banking";
import { sample } from "../samples/banking";

/** 0573 AddressVerification: proving an address: the address typed in its fields, a recent bill or statement attached as proof. */
export function Demo() {
  return (
    <View class="gap-6">
      <AddressVerification countries={sample.countries} value={sample.address_value} files={sample.address_files} />
      <AddressVerification countries={sample.countries} value={[]} files={[]} variant="column" />
    </View>
  );
}
