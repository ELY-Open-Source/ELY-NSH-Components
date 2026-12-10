import { View } from "nsh";
import { PaymentFailureRetry } from "ely/banking";
import { sample } from "../samples/banking";

/** 0550 PaymentFailureRetry: a payment that failed: why in a red alert, what to try listed, retried with a busy key or paid another way; the error code under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PaymentFailureRetry reason={sample.failure_reason} code="05" />
      <PaymentFailureRetry reason={sample.failure_reason} code="51" variant="warning" />
    </View>
  );
}
