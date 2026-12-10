import { View } from "nsh";
import { DoorbellRing } from "ely/home";

/** 1543 DoorbellRing: someone rang: the doorbell's snapshot with the time, and keys to answer, send a quick reply or ignore. */
export function Demo() {
  return (
    <View class="gap-6">
      <DoorbellRing src="asset:/gallery/assets/take2.png" time="14:02" />
      <DoorbellRing src="asset:/gallery/assets/take3.png" time="09:47" variant="plate" />
    </View>
  );
}
