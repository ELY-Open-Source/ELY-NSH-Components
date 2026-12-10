import { View } from "nsh";
import { PackingList } from "ely/travel";
import { sample } from "../samples/travel";

/** 1831 PackingList: what to pack: a ring of how much is packed, the items to tick, and a field to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <PackingList items={sample.packing} packed={sample.packed} />
      <PackingList items={sample.packing} packed={[]} variant="cards" />
    </View>
  );
}
