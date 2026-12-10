import { View } from "nsh";
import { PairingScan } from "ely/home";
import { sample } from "../samples/home";

/** 1597 PairingScan: looking for new devices nearby: a spinner while it looks, the devices found with their protocol, and a key to stop or look again. */
export function Demo() {
  return (
    <View class="gap-6">
      <PairingScan running found={sample.found_devices} protocols={sample.found_protocols} />
      <PairingScan found={[]} protocols={[]} variant="bars" />
    </View>
  );
}
