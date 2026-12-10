import { View } from "nsh";
import { SortDropdown } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0613 SortDropdown: the order results come in, picked from a dropdown with the current order ticked, its direction flipped by an arrow beside it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SortDropdown orders={sample.orders} />
      <SortDropdown orders={sample.orders} value={2} variant="quiet" size="large" />
    </View>
  );
}
