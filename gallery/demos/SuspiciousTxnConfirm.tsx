import { View } from "nsh";
import { SuspiciousTxnConfirm } from "ely/banking";
import { sample } from "../samples/banking";

/** 0582 SuspiciousTxnConfirm: a held payment to approve: the question large, its details listed, a countdown before it is blocked, a held yes and a plain no. */
export function Demo() {
  return (
    <View class="gap-6">
      <SuspiciousTxnConfirm details={sample.fraud_details} deadline={Date.now() + 900000} />
      <SuspiciousTxnConfirm details={sample.fraud_details} deadline={Date.now() + 900000} variant="inline" />
    </View>
  );
}
