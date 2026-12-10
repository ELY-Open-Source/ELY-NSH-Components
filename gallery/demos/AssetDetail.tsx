import { View } from "nsh";
import { AssetDetail } from "ely/industry";
import { sample } from "../samples/industry";

/** 2205 AssetDetail: one asset: its name and tag, its picture, its specifications, and keys to raise a work order or see its history. */
export function Demo() {
  return (
    <View class="gap-6">
      <AssetDetail name="Feed pump" tag="P-101A" src="asset:/gallery/assets/panel.png" terms={sample.spec_terms} details={sample.spec_details} />
      <AssetDetail name="Feed pump" tag="P-101B" src="asset:/gallery/assets/panel.png" terms={sample.spec_terms} details={sample.spec_details} variant="cells" />
    </View>
  );
}
