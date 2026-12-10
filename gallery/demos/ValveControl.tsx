import { View } from "nsh";
import { ValveControl } from "ely/industry";

/** 2188 ValveControl: a valve's faceplate: its tag, an open or close command, the position to drive it to, and the limit switches lit at the ends. */
export function Demo() {
  return (
    <View class="gap-6">
      <ValveControl tag="XV-301" position={65} />
      <ValveControl tag="FV-118" position={0} locked variant="ink" />
    </View>
  );
}
