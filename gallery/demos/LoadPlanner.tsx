import { View } from "nsh";
import { LoadPlanner } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0761 LoadPlanner: filling a truck: orders ticked onto it, its weight and volume against capacity as lamp bars, an overload called out before loading. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoadPlanner orders={sample.load_orders} weights={[1200, 3400, 860, 5100]} volumes={[6, 18, 4.5, 22]} capacity={[12000, 60]} />
      <LoadPlanner orders={sample.load_orders} weights={[1200, 3400, 860, 5100]} volumes={[6, 18, 4.5, 22]} capacity={[12000, 60]} variant="dot" />
    </View>
  );
}
