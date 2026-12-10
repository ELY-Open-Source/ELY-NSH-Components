import { View } from "nsh";
import { ComplianceAttestation } from "ely/finance";
import { sample } from "../samples/finance";

/** 0449 ComplianceAttestation: the periodic attestation: each policy acknowledged, required ones gating the signature, the signer signing below. */
export function Demo() {
  return (
    <View class="gap-6">
      <ComplianceAttestation policies={sample.policies} />
      <ComplianceAttestation policies={sample.policies} variant="ink" />
    </View>
  );
}
