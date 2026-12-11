import { View } from "nsh";
import { UtilityNetwork } from "ely/gov";
import { sample } from "../samples/gov";

/** 2448 UtilityNetwork: the underground utility network: the open leak count in a badge, and the networks broken down into their lines with size, depth and state. */
export function Demo() {
  return (
    <View class="gap-6">
      <UtilityNetwork rows={sample.network_rows} depths={[0, 1, 1, 0, 1, 0, 1]} leaks={2} />
      <UtilityNetwork rows={sample.network_rows} depths={[0, 1, 1, 0, 1, 0, 1]} leaks={0} variant="outline" />
    </View>
  );
}
