import { View } from "nsh";
import { RouteProgressBar } from "ely/logistics";

/** 0796 RouteProgressBar: how far through the route: one lamp per stop lit as each is done, stops done and left, and the time back at the depot. */
export function Demo() {
  return (
    <View class="gap-6">
      <RouteProgressBar done={18} total={42} back="16:40" />
      <RouteProgressBar done={30} total={42} back="15:55" variant="dot" />
    </View>
  );
}
