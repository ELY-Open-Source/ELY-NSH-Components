import { View } from "nsh";
import { ClaimForm } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0804 ClaimForm: claiming for a lost or damaged shipment: the waybill, what happened, the amount claimed, a description and the supporting files, filed with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClaimForm files={sample.claim_files} sizes={[412000, 88000]} />
      <ClaimForm files={[]} sizes={[]} variant="bare" />
    </View>
  );
}
