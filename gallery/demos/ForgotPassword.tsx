import { View } from "nsh";
import { ForgotPassword } from "ely/saas";

/** 1049 ForgotPassword: asking for a reset link: the email it goes to, a send key that turns to send-again once used, and a link back to sign in. */
export function Demo() {
  return (
    <View class="gap-6">
      <ForgotPassword loading={false} />
      <ForgotPassword loading={false} variant="outline" size="large" />
    </View>
  );
}
