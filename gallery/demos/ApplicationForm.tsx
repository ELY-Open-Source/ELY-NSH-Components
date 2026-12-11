import { View } from "nsh";
import { ApplicationForm } from "ely/gov";
import { sample } from "../samples/gov";

/** 2415 ApplicationForm: applying for a service in three steps: who applies, what is asked, then a review of the answers and a declaration. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApplicationForm service={sample.service} />
      <ApplicationForm service={sample.service} variant="numbered" size="small" />
    </View>
  );
}
