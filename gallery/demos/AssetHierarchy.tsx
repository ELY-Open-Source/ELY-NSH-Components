import { View } from "nsh";
import { AssetHierarchy } from "ely/industry";
import { sample } from "../samples/industry";

/** 2218 AssetHierarchy: the plant as a tree: site, area, line and asset nested, each with its kind and state, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <AssetHierarchy rows={sample.hierarchy} depths={[0, 1, 2, 3, 3, 2, 3, 1]} />
      <AssetHierarchy rows={sample.hierarchy} depths={[0, 1, 2, 3, 3, 2, 3, 1]} variant="outline" />
    </View>
  );
}
