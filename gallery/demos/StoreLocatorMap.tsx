import { View } from "nsh";
import { StoreLocatorMap } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0622 StoreLocatorMap: stores plotted by their offset from you with a table of name, distance and hours beside; a row sets the store and shows its details. */
export function Demo() {
  return (
    <View class="gap-6">
      <StoreLocatorMap names={sample.stores} points={sample.store_points} hours={sample.store_hours} addresses={sample.store_addresses} />
      <StoreLocatorMap names={sample.stores} points={sample.store_points} hours={sample.store_hours} addresses={sample.store_addresses} variant="striped" />
    </View>
  );
}
