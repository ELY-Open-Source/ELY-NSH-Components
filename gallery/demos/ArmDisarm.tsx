import { View } from "nsh";
import { ArmDisarm } from "ely/home";
import { sample } from "../samples/home";

/** 1546 ArmDisarm: arm or disarm in one row, with the exit delay counting down to the moment the alarm goes live. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArmDisarm mode={2} until={sample.exit_delay} />
      <ArmDisarm mode={0} until={0} variant="solid" />
    </View>
  );
}
