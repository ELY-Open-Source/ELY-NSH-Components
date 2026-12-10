import { View } from "nsh";
import { IncidentReport } from "ely/education";

/** 1025 IncidentReport: reporting something that happened at school: what kind, how serious, when and where, who was involved, what happened, photos, and a key that files the report once the kind and account are given. */
export function Demo() {
  return (
    <View class="gap-6">
      <IncidentReport />
      <IncidentReport variant="bare" size="small" />
    </View>
  );
}
