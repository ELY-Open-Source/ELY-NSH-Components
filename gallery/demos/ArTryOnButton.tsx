import { View } from "nsh";
import { ArTryOnButton } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0606 ArTryOnButton: a key that opens the camera in a sheet to try the product on, with how to frame yourself; without a camera feed it says the device cannot. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArTryOnButton product={sample.products[2]} />
      <ArTryOnButton product={sample.products[2]} variant="accent" size="large" />
    </View>
  );
}
