import { View } from "nsh";
import { CopyrightCheck } from "ely/media";
import { sample } from "../samples/media";

/** 2030 CopyrightCheck: checking an upload for claims: a ring filling while it scans, then a clear stamp or each claim with its owner, the span it covers and a dispute key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CopyrightCheck scanned={0.6} />
      <CopyrightCheck scanned={1} claims={sample.claims} owners={sample.claim_owners} spans={sample.claim_spans} variant="segments" />
    </View>
  );
}
