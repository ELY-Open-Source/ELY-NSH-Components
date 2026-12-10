import { View } from "nsh";
import { WasherStatus } from "ely/home";

/** 1515 WasherStatus: the washing machine: the program, where the cycle is, the time left, and a key to pause. */
export function Demo() {
  return (
    <View class="gap-6">
      <WasherStatus program="Cotton 40°" stage={1} left="0:42" />
      <WasherStatus program="Quick 30" stage={3} left="0:00" variant="numbered" />
    </View>
  );
}
