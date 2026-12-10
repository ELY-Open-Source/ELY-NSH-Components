import { View } from "nsh";
import { CardActivationFlow } from "ely/banking";

/** 0520 CardActivationFlow: a new card switched on in three steps: its last four digits and expiry, the code sent by text, then a PIN of its own. */
export function Demo() {
  return (
    <View class="gap-6">
      <CardActivationFlow />
      <CardActivationFlow variant="numbered" size="large" />
    </View>
  );
}
