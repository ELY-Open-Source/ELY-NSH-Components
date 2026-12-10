import { View } from "nsh";
import { AuditChecklist } from "ely/industry";
import { sample } from "../samples/industry";

/** 2256 AuditChecklist: an audit to run: each clause with a finding to mark — conforms, minor, major or not applicable — and how far through the audit is. */
export function Demo() {
  return (
    <View class="gap-6">
      <AuditChecklist clauses={sample.clauses} />
      <AuditChecklist clauses={sample.clauses} variant="solid" />
    </View>
  );
}
