import { View } from "nsh";
import { AuditTrailAi } from "ely/ai";
import { sample } from "../samples/ai";

/** 2629 AuditTrailAi: the audit trail of AI actions: a search, each action on a timeline with when and who, and a key to export it. */
export function Demo() {
  return (
    <View class="gap-6">
      <AuditTrailAi events={sample.audit_events} times={sample.audit_times} actors={sample.audit_actors} />
      <AuditTrailAi events={sample.audit_events} times={sample.audit_times} actors={sample.audit_actors} variant="rail" />
    </View>
  );
}
