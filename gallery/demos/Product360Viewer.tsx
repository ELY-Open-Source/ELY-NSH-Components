import { View } from "nsh";
import { Product360Viewer } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0605 Product360Viewer: a product turned on an endless dial: each detent shows the next frame of the spin, the angle read out beside it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Product360Viewer title={sample.products[0]} frames={sample.spin} />
      <Product360Viewer title={sample.products[0]} frames={sample.spin} variant="bare" size="large" />
    </View>
  );
}
