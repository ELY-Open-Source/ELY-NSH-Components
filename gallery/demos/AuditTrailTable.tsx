import { View } from "nsh";
import { AuditTrailTable } from "ely/finance";
import { sample } from "../samples/finance";

/** 0447 AuditTrailTable: every change to the account: who did what and when, filtered by kind, earlier entries loaded on demand. */
export function Demo() {
  return (
    <View class="gap-6">
      <AuditTrailTable actors={sample.audit_actors} actions={sample.audit_actions} kinds={sample.audit_kinds} times={sample.audit_times} />
      <AuditTrailTable actors={sample.audit_actors} actions={sample.audit_actions} kinds={sample.audit_kinds} times={sample.audit_times} variant="lines" />
    </View>
  );
}
