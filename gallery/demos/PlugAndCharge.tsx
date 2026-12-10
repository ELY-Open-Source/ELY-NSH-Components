import { View } from "nsh";
import { PlugAndCharge } from "ely/car";
import { sample } from "../samples/car";

/** 1706 PlugAndCharge: plug and charge: a switch to let the car pay when plugged in, the contract it uses, and a key to manage it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlugAndCharge checked details={sample.contract_details} />
      <PlugAndCharge details={sample.contract_details} variant="cells" />
    </View>
  );
}
