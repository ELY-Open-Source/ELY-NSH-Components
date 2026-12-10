import { View } from "nsh";
import { BundleBuilder } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0675 BundleBuilder: build-your-own set: pick a fixed number of products as chips, a counter of how many are in, the set price, and an add key that wakes when the set is full. */
export function Demo() {
  return (
    <View class="gap-6">
      <BundleBuilder items={sample.bundle_pool} count={3} price={45} currency="USD" />
      <BundleBuilder items={sample.bundle_pool} count={3} price={45} currency="USD" variant="accent" />
    </View>
  );
}
