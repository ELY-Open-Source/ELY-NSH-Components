import { View } from "nsh";
import { MediaSourceSwitch } from "ely/car";

/** 1653 MediaSourceSwitch: where the sound comes from: radio, phone, USB or streaming, each a coded tile, the one playing marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <MediaSourceSwitch current={1} />
      <MediaSourceSwitch current={3} variant="strip" />
    </View>
  );
}
