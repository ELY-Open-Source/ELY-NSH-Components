import { View } from "nsh";
import { ResetDevice } from "ely/home";

/** 1611 ResetDevice: a factory reset: a warning on what is lost, and a reset key that asks once more before it acts. */
export function Demo() {
  return (
    <View class="gap-6">
      <ResetDevice />
      <ResetDevice variant="plain" />
    </View>
  );
}
