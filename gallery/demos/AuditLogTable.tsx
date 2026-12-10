import { View } from "nsh";
import { AuditLogTable } from "ely/saas";
import { sample } from "../samples/saas";

/** 1095 AuditLogTable: the audit trail: active filters as tags over a table of who did what to which item and when, paged, with a key to export. */
export function Demo() {
  return (
    <View class="gap-6">
      <AuditLogTable actors={sample.people} actions={sample.audit_actions} targets={sample.audit_targets} times={sample.activity_times} filters={sample.audit_filters} pages={12} />
      <AuditLogTable actors={sample.people} actions={sample.audit_actions} targets={sample.audit_targets} times={sample.activity_times} filters={[]} pages={3} variant="ledger" />
    </View>
  );
}
