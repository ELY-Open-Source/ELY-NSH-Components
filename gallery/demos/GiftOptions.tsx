import { View } from "nsh";
import { GiftOptions } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0637 GiftOptions: sending it as a gift: a switch that opens a message box, a wrap choice and a tick to leave prices off the slip. */
export function Demo() {
  return (
    <View class="gap-6">
      <GiftOptions wraps={sample.wraps} costs={sample.wrap_costs} max={240} />
      <GiftOptions wraps={sample.wraps} costs={sample.wrap_costs} max={240} variant="dot" />
    </View>
  );
}
