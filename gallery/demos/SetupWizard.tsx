import { View } from "nsh";
import { SetupWizard } from "ely/saas";
import { sample } from "../samples/saas";

/** 1060 SetupWizard: setting up a new account in steps: the person's name and role, teammates to invite by email, the tools to connect, then a summary before finishing. */
export function Demo() {
  return (
    <View class="gap-6">
      <SetupWizard roles={sample.job_roles} integrations={sample.integrations} />
      <SetupWizard roles={sample.job_roles} integrations={sample.integrations} variant="numbered" size="large" />
    </View>
  );
}
