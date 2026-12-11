import { View } from "nsh";
import { ComplaintForm } from "ely/gov";
import { sample } from "../samples/gov";

/** 2425 ComplaintForm: a complaint or suggestion: its kind, the department, what happened, an anonymous switch, and a phone number for a reply unless anonymous. */
export function Demo() {
  return (
    <View class="gap-6">
      <ComplaintForm departments={sample.departments} />
      <ComplaintForm departments={sample.departments} variant="bare" />
    </View>
  );
}
