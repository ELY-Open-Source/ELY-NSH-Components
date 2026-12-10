import { View } from "nsh";
import { AssetClassBreakdown } from "ely/finance";
import { sample } from "../samples/finance";

/** 0408 AssetClassBreakdown: the portfolio by asset class as stacked bars against the target mix, each class's drift listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <AssetClassBreakdown classes={sample.classes} actual={[52, 20, 13, 9, 6]} target={[50, 25, 10, 10, 5]} />
      <AssetClassBreakdown classes={sample.classes} actual={[52, 20, 13, 9, 6]} target={[50, 25, 10, 10, 5]} variant="stacked" />
    </View>
  );
}
