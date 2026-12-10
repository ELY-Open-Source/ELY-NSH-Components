import { View } from "nsh";
import { FilterLife } from "ely/home";
import { sample } from "../samples/home";

/** 1572 FilterLife: a filter's life left, when it was last changed, and keys to order a new one or reset the count. */
export function Demo() {
  return (
    <View class="gap-6">
      <FilterLife name="Air purifier" left={12} changed={sample.changed_at} />
      <FilterLife name="Fridge water filter" left={80} changed={sample.changed_at} variant="scan" />
    </View>
  );
}
