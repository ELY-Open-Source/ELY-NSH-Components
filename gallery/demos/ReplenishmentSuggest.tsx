import { View } from "nsh";
import { ReplenishmentSuggest } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0747 ReplenishmentSuggest: suggested restocks, each with its supplier and a quantity that can be changed before ordering; lines set to zero drop out, the order's cost totalled and placed with one key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReplenishmentSuggest skus={sample.skus} suppliers={sample.restock_lines} quantities={[24, 6, 40, 12]} costs={[17.2, 16.1, 32, 3.7]} currency="EUR" />
      <ReplenishmentSuggest skus={sample.skus} suppliers={sample.restock_lines} quantities={[24, 6, 40, 12]} costs={[17.2, 16.1, 32, 3.7]} currency="EUR" variant="spin" />
    </View>
  );
}
