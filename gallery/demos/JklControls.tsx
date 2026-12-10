import { View } from "nsh";
import { JklControls } from "ely/video";

/** 1403 JklControls: the J, K and L keys for shuttling: back faster, stop, on faster, with the speed shown. */
export function Demo() {
  return (
    <View class="gap-6">
      <JklControls speed={2} />
      <JklControls speed={-4} variant="primary" />
    </View>
  );
}
