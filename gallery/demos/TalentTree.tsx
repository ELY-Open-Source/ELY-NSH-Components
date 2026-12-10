import { View } from "nsh";
import { TalentTree } from "ely/game";
import { sample } from "../samples/game";

/** 2119 TalentTree: talents in tiers: each tier opens once enough points are spent in the ones above, each talent a key to learn it, and the points spent shown on a bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <TalentTree talents={sample.talents} learned={[0, 4]} points={3} />
      <TalentTree talents={sample.talents} learned={[1, 2, 3, 5]} points={1} variant="accent" />
    </View>
  );
}
