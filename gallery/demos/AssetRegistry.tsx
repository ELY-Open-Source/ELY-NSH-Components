import { View } from "nsh";
import { AssetRegistry } from "ely/industry";
import { sample } from "../samples/industry";

/** 2204 AssetRegistry: the asset register: how many assets, a search over them, and each asset's tag, name, location and status in a table to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <AssetRegistry rows={sample.assets} />
      <AssetRegistry rows={sample.assets} variant="ledger" />
    </View>
  );
}
