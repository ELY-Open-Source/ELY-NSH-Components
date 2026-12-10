import { View } from "nsh";
import { PutawayTask } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0726 PutawayTask: one putaway: what to move and how many from where, the target bin as bars, and a field the bin is scanned into; the right bin unlocks done. */
export function Demo() {
  return (
    <View class="gap-6">
      <PutawayTask sku={sample.skus[0]} quantity={12} from={sample.doors[1]} bin={sample.bins[0][2]} />
      <PutawayTask sku={sample.skus[1]} quantity={4} from={sample.doors[0]} bin={sample.bins[1][0]} variant="plate" />
    </View>
  );
}
