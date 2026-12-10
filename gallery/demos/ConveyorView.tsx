import { View } from "nsh";
import { ConveyorView } from "ely/industry";
import { sample } from "../samples/industry";

/** 2191 ConveyorView: a conveyor: each zone lit when loaded, items per minute on a counter, and keys to run or stop the belt. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConveyorView name="CV-2 Packing" zones={sample.zones} loaded={[0, 2, 3]} rate={42} running />
      <ConveyorView name="CV-5 Return" zones={sample.zones} loaded={[]} rate={0} variant="strip" />
    </View>
  );
}
