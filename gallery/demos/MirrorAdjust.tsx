import { View } from "nsh";
import { MirrorAdjust } from "ely/car";

/** 1679 MirrorAdjust: the door mirrors: which mirror, a pad to aim it, and a switch to fold them in. */
export function Demo() {
  return (
    <View class="gap-6">
      <MirrorAdjust side={0} aim={[0.5, 0.5]} />
      <MirrorAdjust side={1} aim={[0.6, 0.4]} checked variant="scope" />
    </View>
  );
}
