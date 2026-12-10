import { View } from "nsh";
import { DeliveryAttemptForm } from "ely/logistics";

/** 0785 DeliveryAttemptForm: a delivery that did not happen: why, what happens next, a note for the recipient, recorded with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeliveryAttemptForm />
      <DeliveryAttemptForm variant="card" />
    </View>
  );
}
